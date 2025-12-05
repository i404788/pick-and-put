use std::collections::BTreeMap;
use std::f64::consts::PI;

use feox_db::Table;
use image::GrayImage;
use image::{DynamicImage, Rgba};
use nalgebra::{Matrix3, Vector2};
use pick_and_put_lib::computer_vision::find_bounding_rect;
use protocol::math::{RangeFieldF32, RangeFieldF64};

use crate::active_run::{ActiveRunNext, active_run_step_continues};
use crate::camera::mm_to_px;
use crate::database::{Behaviour, CompDef, Feeder, ProgramDefComp, Tray};
use crate::head::{HeadPosition, POSITION, get_moveman, move_wait, nearest_camera_frame};
use crate::nozzle::get_nozzleman;
use crate::pickplace::placedown;
use crate::position::Position;
use crate::*;

#[derive(Debug, Clone, serde::Deserialize, serde::Serialize)]
#[serde(tag = "type")]
#[qubit::ts]
pub enum ActiveRunStep {
  PickUpFeeder {
    nozzle_id: u8,
    #[ts(as = "String")]
    feeder_id: ulid::Ulid,
    #[ts(as = "String")]
    comp_def_id: ulid::Ulid,
  },

  PlaceDown {
    nozzle_id: u8,
    pcb_x: f64,
    pcb_y: f64,
    rotation: f32,
    #[ts(as = "String")]
    comp_def_id: ulid::Ulid,
  },

  ScanNozzles {
    expected: BTreeMap<u8, ProgramDefComp>,
    capture_args: camera::CaptureArgs,
  },
}

pub struct StepCache {
  pub compdefs: Table<CompDef>,
  pub feeders: Table<Feeder>,
  pub trays: Table<Tray>,
}

impl Default for StepCache {
  fn default() -> Self {
    Self {
      compdefs: Table::<CompDef>::new(),
      feeders: Table::<Feeder>::new(),
      trays: Table::<Tray>::new(),
    }
  }
}

static LAST_PICKUP: std::sync::LazyLock<scc::HashMap<ulid::Ulid, tokio::time::Instant>> =
  std::sync::LazyLock::new(|| scc::HashMap::new());

impl ActiveRunStep {
  pub async fn run(
    &self,
    active: &mut super::ActiveRun,
    cache: &StepCache,
    current_index: usize,
    ttl: usize,
  ) -> crate::Result<Option<ActiveRunNext>> {
    match self {
      ActiveRunStep::PlaceDown {
        nozzle_id,
        rotation,
        pcb_x,
        pcb_y,
        comp_def_id,
      } => {
        let comp_def = cache.compdefs.get_one(*comp_def_id)?;
        let comp_def = comp_def.unarchived()?;

        let matrix_pcb = active.matrix_pcb.unwrap_or_else(|| {
          log::warn!("No PCB matrix set, using identity matrix");
          Matrix3::identity()
        });

        let point = nalgebra::Point2::new(*pcb_x, *pcb_y);
        println!("original: {point:?}");
        let point = matrix_pcb.transform_point(&point);
        println!("+ matrix pcb   : {point:?}");

        let scan = active.matrix_nozzles.remove(nozzle_id).unwrap_or_else(|| {
          log::warn!("No nozzle matrix set, using identity matrix");
          active_run::NozzleScan::default()
        });

        let rotation_error = find_nearest_scan_theta(
          scan.scanned_angle.to_radians(),
          scan.placement_angle.to_radians(),
        );

        let positional_error = Matrix3::new_rotation(-rotation_error)
          .transform_vector(&Vector2::new(-scan.scanned_x, -scan.scanned_y));

        println!("+ matrix nozzle: {point:?} {rotation:?}");

        // We rotate in the nozzle scan step. However, let's rotate back when we can.

        let (pcb_width, pcb_height) = active.board_size_transformed();
        let (x, y) = crate::position::Position::OnPcb {
          x: point.x,
          y: point.y,
          pcb_width,
          pcb_height,
        }
        .into_xy()?;

        // let point = point + ctor2::new(positional_error.x, -positional_error.y);
        let x = x + positional_error.x;
        let y = y - positional_error.y;

        pickplace::placedown(&pickplace::PlaceDown {
          nozzle_id: *nozzle_id,
          speed_prec: Some(active.speed_prec),
          to: pickplace::PlacedownTo::Place {
            x,
            y,
            z: Some(0.0 + comp_def.size_z.unwrap_or(0.0)),
            rotation: Some((scan.placement_angle - rotation_error.to_degrees()) as f32),
          },
        })
        .await?;

        if comp_def.feeder_params.is_none()
          || comp_def.feeder_params.unwrap().confirmed != Some(true)
        {
          let was_running_continues = active_run_step_continues::RUN_STATE
            .replace(active_run::ActiveRunContinues::None)
            .await;

          return Ok(Some(ActiveRunNext::ConfirmPlacedComponent {
            placedown_step: current_index,
            comp_def_id: *comp_def_id,
            run_continues: was_running_continues,
          }));
        }

        Ok(None)
      }

      ActiveRunStep::PickUpFeeder {
        feeder_id,
        nozzle_id,
        comp_def_id,
      } => {
        let comp_def = cache.compdefs.get_one(*comp_def_id)?;
        let comp_def = comp_def.unarchived()?;

        let feeder_params = comp_def
          .feeder_params
          .clone()
          .ok_or(PnpError::UnexpectedError(format!(
            "Footprint {} has not been registered yet, please configure it and retry",
            comp_def.name
          )))?;

        let mut feeder = cache.feeders.get_one(*feeder_id)?.unarchived()?;

        if let Behaviour::Tray {
          tray_id,
          ref filled_slots,
        } = feeder.behaviour
        {
          let _tray = cache.trays.get_one(tray_id)?.unarchived()?;

          if filled_slots.is_empty() {
            return Err(PnpError::TrayEmpty { tray_id });
          }
        };

        let from = pickplace::PickUpFrom::Feeder {
          feeder_id: *feeder_id,
          params: feeder_params,
        };

        pickplace::pickup(
          &pickplace::Pickup {
            speed_prec: Some(active.speed_prec),
            nozzle_id: *nozzle_id,
            from,
          },
          cache,
          Some(&comp_def),
          LAST_PICKUP.get_async(feeder_id).await.map(|v| *v.get()),
        )
        .await?;

        LAST_PICKUP
          .upsert_async(*feeder_id, tokio::time::Instant::now())
          .await;

        if let Behaviour::Tray {
          tray_id,
          ref mut filled_slots,
        } = feeder.behaviour
        {
          filled_slots.pop_first();
          cache.feeders.set_one(tray_id, &feeder)?;
        }
        Ok(None)
      }

      ActiveRunStep::ScanNozzles {
        expected,
        capture_args,
        ..
      } => {
        let mut retry_steps = vec![];

        // Nozzles have settled
        let nozzleman = get_nozzleman().await;
        nozzleman.wait_for_idle().await?;

        let moveman = get_moveman().await;
        let status: HeadPosition = moveman.status().await?.try_into()?;
        let side = nearest_camera_frame(status.current_x.into(), status.current_y.into());

        let mut scan_process = tokio::task::JoinSet::new();

        // TODO(perf): perform in order of nearest to camera
        // TODO(perf): if all components small, try triggered camera
        for (nozzle_id, program_comp) in expected {
          let comp_def = cache.compdefs.get_one(program_comp.id)?;
          let comp_def = comp_def.unarchived()?;

          let mut capture_args = *capture_args;
          if let Some(cap_overrides) = comp_def.capture_args {
            capture_args.brightness_prec = cap_overrides
              .brightness_prec
              .or(cap_overrides.brightness_prec);
            capture_args.flash_inner = cap_overrides.flash_inner.or(capture_args.flash_inner);
            capture_args.flash_middle = cap_overrides.flash_middle.or(capture_args.flash_middle);
            capture_args.flash_outer = cap_overrides.flash_outer.or(cap_overrides.flash_outer);
          }

          let capture = capture_component(
            *nozzle_id,
            capture_args,
            &comp_def,
            active.speed_prec,
            program_comp.angle.unwrap_or(0.0),
          )
          .await?;

          let comp_def = comp_def.clone();
          let nozzle_id = *nozzle_id;
          let placement_angle = program_comp.angle.unwrap_or(0.0) as f64;
          scan_process.spawn_blocking(move || {
            (
              nozzle_id,
              analyze_component_scan(capture, nozzle_id, side, &comp_def, placement_angle),
            )
          });
        }

        while let Some(result) = scan_process.join_next().await {
          let (nozzle_id, result) = result.expect("Analyze task failed to run");

          if let Some(scan) = result? {
            active.matrix_nozzles.insert(scan.nozzle_id, scan);
          } else {
            log::warn!("No component found for nozzle {nozzle_id} on side {side:?}");
            placedown(&pickplace::PlaceDown {
              nozzle_id,
              to: pickplace::PlacedownTo::Waste,
              speed_prec: Some(active.speed_prec),
            })
            .await?;

            let retry_step_id = find_pickup_step(active, current_index, nozzle_id).await?;
            retry_steps.push(retry_step_id);
          }
        }

        if retry_steps.is_empty() {
          Ok(None)
        } else {
          Ok(Some(ActiveRunNext::RetrySteps {
            // Return to ME. To get scanned again.
            return_to: current_index,
            steps: retry_steps,
            ttl,
          }))
        }
      }
    }
  }
}

/// In radians
fn find_nearest_scan_theta(scan_angle: f64, placement_angle: f64) -> f64 {
  let field = -(PI / 4.0)..=(PI / 4.0);

  let scan_angle = RangeFieldF64::new(scan_angle, &field);
  let placement_angle = RangeFieldF64::new(placement_angle, &field);
  println!("scan {scan_angle:?} {placement_angle:?}");

  // Negative scan angle since it's inverted compared to placement angle
  (-scan_angle - placement_angle).into()
}

async fn find_pickup_step(
  active: &mut super::ActiveRun,
  current_index: usize,
  nozzle_id: u8,
) -> crate::Result<usize> {
  active.steps[0..current_index]
    .iter()
    .rev()
    // TODO: Or Tray
    .position(
      |s| matches!(s, ActiveRunStep::PickUpFeeder { nozzle_id: nzid, .. } if nzid == &nozzle_id),
    )
    .map(|pos| current_index - pos - 1) // We reversed this iter so we need to apply that to the result.
    .ok_or(PnpError::UnexpectedError(format!(
      "No pickup step for nozzle {nozzle_id} after align"
    )))
}

async fn capture_component(
  nozzle_id: u8,
  mut args: camera::CaptureArgs,
  comp_def: &database::CompDef,
  speed_prec: f32,
  placement_angle: f32,
) -> crate::Result<GrayImage> {
  let nozzleman = get_nozzleman().await;

  nozzleman
    .rotate_nozzle_minimal(nozzle_id, placement_angle, None, None)
    .await?;

  // FIXME: ref table feeder & nearest cam
  let pos = POSITION.cloned().await;
  let side = nearest_camera_frame(pos.current_x as f64, pos.current_y as f64);
  let (cam_x, cam_y) = match side {
    CameraSide::Back => Position::CameraBack.into_xy()?,
    CameraSide::Front => Position::CameraFront.into_xy()?,

    side => {
      panic!("Invalid camera for component capture {side:?}");
    }
  };

  move_wait(head::HeadMoveTo::new_nozzle(cam_x, cam_y, nozzle_id).with_speed_prec(speed_prec))
    .await?;

  let z_offset = comp_def.size_z.unwrap_or(0.).clamp(-4., 12.);
  nozzleman
    .move_nozzle(nozzle_id, 8. + z_offset, None, None)
    .await?;
  nozzleman.wait_for_idle().await?;

  // Adjust camera crop based on component size
  let component_size = comp_def
    .size_x
    .unwrap_or(10.)
    .max(comp_def.size_y.unwrap_or(10.)) as f64;
  let cam_size = mm_to_px(component_size * 2., CameraSide::Front).ceil() as usize;
  args.force_size = Some(cam_size.clamp(200, 960));
  log::info!(
    "Using camera resolution {:?} for {component_size}mm",
    args.force_size
  );

  let image = camera::capture(side, &args).await;

  nozzleman
    .move_nozzle(nozzle_id, 20. + z_offset, None, None)
    .await?;

  image
}

fn analyze_component_scan(
  gray_img: GrayImage,
  nozzle_id: u8,
  side: CameraSide,
  comp_def: &database::CompDef,
  placement_angle: f64,
) -> crate::Result<Option<super::NozzleScan>> {
  let img_width = gray_img.width() as f64;
  let img_height = gray_img.height() as f64;
  let dyn_img: DynamicImage = gray_img.clone().into();

  let Some(rect) = find_bounding_rect(&gray_img.into()) else {
    format_rlog!("Scanned nozzle {nozzle_id} on {side:?} no component")
      .with_image_marked(dyn_img, "empty")
      .publish();

    return Ok(None);
  };

  if comp_def.size_x.is_some() && comp_def.size_y.is_some() {
    let got_w = px_to_mm(rect.width(), CameraSide::Back);
    let got_h = px_to_mm(rect.height(), CameraSide::Back);
    let exp_w = comp_def.size_x.unwrap() as f64;
    let exp_h = comp_def.size_y.unwrap() as f64;
    let t = 0.50; // Tolerance

    let vertically = (got_w - exp_w).abs() < t && (got_h - exp_h).abs() < t;
    let horizontally = (got_w - exp_h).abs() < t && (got_h - exp_w).abs() < t;

    // Check if dimensions are within tolerance
    // Sometimes the gotten w is actually the height, so check both ways
    if !vertically && !horizontally {
      format_rlog!(
      "Scanned nozzle {nozzle_id} on {side:?} but component size mismatch\n  {got_w:.2} x {got_h:.2} vs expected {exp_w:.2} x {exp_h:.2}"
    )
    .with_image(dyn_img)
    .with_drawn(|img| {
      use imageproc::drawing::*;
      if rect.nonzero_size() {
        draw_hollow_polygon_mut(img, &rect.polygon_f32(), Rgba([255, 0, 0, 255]));
      }
    })
    .publish();

      return Ok(None);
    }
  }

  let center = rect.center();
  let scanned_x = px_to_mm(center.x - img_width / 2.0, CameraSide::Back);
  let scanned_y = px_to_mm(center.y - img_height / 2.0, CameraSide::Back);
  let scanned_angle = rect.rotation();

  // Run log/image upload async
  tokio::task::spawn_blocking(move || {
    format_rlog!("Scanned nozzle {nozzle_id} on {side:?}\nwith component ({scanned_x:.2}, {scanned_y:.2} {scanned_angle:.0}°)")
    .with_image_marked(dyn_img, format!("size: {:.2}x{:.2}", px_to_mm(rect.width(), side), px_to_mm(rect.height(), side)))
    .with_crosshair()
    .with_drawn(|img| {
      use imageproc::drawing::*;
      if rect.nonzero_size() {
        draw_hollow_polygon_mut(img, &rect.polygon_f32(), image::Rgba([255, 0, 0, 255]));
      }
      draw_cross_mut(img, image::Rgba([0, 255, 0, 255]), img.height() as i32 / 2, img.width() as i32 / 2);
    })
    .publish();
  });

  Ok(Some(super::NozzleScan {
    nozzle_id,
    scanned_x,
    scanned_y,
    scanned_angle,
    placement_angle,
  }))
}

async fn scan_single_nozzle(
  nozzle_id: u8,
  side: CameraSide,
  mut args: camera::CaptureArgs,
  comp_def: &database::CompDef,
  speed_prec: f32,
  placement_angle: f32,
) -> crate::Result<Option<super::NozzleScan>> {
  let nozzleman = get_nozzleman().await;

  nozzleman
    .rotate_nozzle(nozzle_id, placement_angle, None, None)
    .await?;

  nozzleman.wait_for_idle().await?;

  args.z_offset = comp_def.size_z;
  let gray_img = camera::capture_nozzle(nozzle_id, side, args, speed_prec).await?;

  let img_width = gray_img.width() as f64;
  let img_height = gray_img.height() as f64;
  let dyn_img: DynamicImage = gray_img.clone().into();

  let Some(rect) = find_bounding_rect(&gray_img.into()) else {
    format_rlog!("Scanned nozzle {nozzle_id} on {side:?} no component")
      .with_image_marked(dyn_img, "empty")
      .publish();

    return Ok(None);
  };

  if comp_def.size_x.is_some() && comp_def.size_y.is_some() {
    let got_w = px_to_mm(rect.width(), CameraSide::Back);
    let got_h = px_to_mm(rect.height(), CameraSide::Back);
    let exp_w = comp_def.size_x.unwrap() as f64;
    let exp_h = comp_def.size_y.unwrap() as f64;
    let t = 0.50; // Tolerance

    let vertically = (got_w - exp_w).abs() < t && (got_h - exp_h).abs() < t;
    let horizontally = (got_w - exp_h).abs() < t && (got_h - exp_w).abs() < t;

    // Check if dimensions are within tolerance
    // Sometimes the gotten w is actually the height, so check both ways
    if !vertically && !horizontally {
      format_rlog!(
      "Scanned nozzle {nozzle_id} on {side:?} but component size mismatch\n  {got_w:.2} x {got_h:.2} vs expected {exp_w:.2} x {exp_h:.2}"
    )
    .with_image(dyn_img)
    .with_drawn(|img| {
      use imageproc::drawing::*;
      draw_hollow_polygon_mut(img, &rect.polygon_f32(), Rgba([255, 0, 0, 255]));
    })
    .publish();

      placedown(&pickplace::PlaceDown {
        nozzle_id,
        to: pickplace::PlacedownTo::Waste,
        speed_prec: None,
      })
      .await?;

      return Ok(None);
    }
  }

  let center = rect.center();
  let scanned_x = px_to_mm(center.x - img_width / 2.0, CameraSide::Back);
  let scanned_y = px_to_mm(center.y - img_height / 2.0, CameraSide::Back);
  let scanned_angle = rect.rotation();

  format_rlog!("Scanned nozzle {nozzle_id} on {side:?}\nwith component ({scanned_x:.2}, {scanned_y:.2} {scanned_angle:.0}°)")
    .with_image_marked(dyn_img, format!("size: {:.2}x{:.2}", px_to_mm(rect.width(), side), px_to_mm(rect.height(), side)))
    .with_crosshair()
    .with_drawn(|img| {
      use imageproc::drawing::*;
      draw_hollow_polygon_mut(img, &rect.polygon_f32(), Rgba([255, 0, 0, 255]));
      draw_cross_mut(img, Rgba([0, 255, 0, 255]), img.height() as i32 / 2, img.width() as i32 / 2);
    })
    .publish();

  #[cfg(feature = "verify-scan")]
  {
    let scan = super::NozzleScan {
      scanned_x,
      scanned_y,
      scanned_angle,
      placement_angle,
    };

    let (cam_x, cam_y) = match side {
      CameraSide::Back => position::Position::CameraBack.into_xy()?,
      CameraSide::Front => position::Position::CameraFront.into_xy()?,

      side => {
        return Err(PnpError::BadRequest(format!(
          "Invalid {side:?} must be back/front"
        )));
      }
    };

    let rotation_error =
      find_nearest_scan_theta(scanned_angle.to_radians(), placement_angle.to_radians());

    let point = Matrix3::new_rotation(-rotation_error)
      .transform_vector(&Vector2::new(-scan.scanned_x, -scan.scanned_y));

    println!("Offset applied: {point:?} err={rotation_error:?}rad");

    // X||Y negated for some reason?
    head::move_wait(
      head::HeadMoveTo::new_nozzle(cam_x + point.x, cam_y - point.y, nozzle_id)
        .with_speed_prec(speed_prec),
    )
    .await?;

    let nozzleman = get_nozzleman().await;

    nozzleman
      .rotate_nozzle(
        nozzle_id,
        placement_angle - rotation_error.to_degrees(),
        None,
        None,
      )
      .await?;

    nozzleman.move_nozzle(nozzle_id, 8., None, None).await?;
    nozzleman.wait_for_idle().await?;

    // sleep(Duration::from_millis(50)).await;
    let image = camera::capture(side, &args).await.unwrap();
    nozzleman.move_nozzle(nozzle_id, 20., None, None).await?;

    let rect = find_bounding_rect(&image.clone().into()).unwrap();
    let center = rect.center();
    let scanned_x = px_to_mm(center.x - (img_width / 2.0), side);
    let scanned_y = px_to_mm(center.y - (img_height / 2.0), side);

    format_rlog!(
      "Second scan: ({scanned_x:.2}, {scanned_y:.2}) {:.2}\nExpected angle {placement_angle:.2}\n{:.2} {:.2} @ {:.2}° (err={:.2}°)",
      rect.rotation(), point.x, point.y, placement_angle - rotation_error.to_degrees(), rotation_error.to_degrees()
    )
    .with_image_marked(
      image.clone(),
      format!(
        "size: {:.2}x{:.2}",
        px_to_mm(rect.width(), side),
        px_to_mm(rect.height(), side)
      ),
    )
    .with_crosshair()
    .with_drawn(|img| {
      use imageproc::drawing::draw_hollow_polygon_mut;
      draw_hollow_polygon_mut(img, &rect.polygon(), Rgba([0, 255, 0, 255]));
    })
    .publish();
  }

  Ok(Some(super::NozzleScan {
    nozzle_id,
    scanned_x,
    scanned_y,
    scanned_angle,
    placement_angle: placement_angle as f64,
  }))
}

#[cfg(test)]
mod test {
  use super::*;

  #[test]
  pub fn test_nearest_scan_theta() {
    // Positive deltas
    let delta = find_nearest_scan_theta(19f64.to_radians(), 155f64.to_radians()).to_degrees();
    assert!((delta - 6.).abs() < 1e-4, "{delta}");

    let delta = find_nearest_scan_theta(25f64.to_radians(), 155f64.to_radians()).to_degrees();
    assert!(delta.abs() < 1e-4, "{delta}");

    let delta = find_nearest_scan_theta(-13f64.to_radians(), -175f64.to_radians()).to_degrees();
    assert!((delta - 8.).abs() < 1e-4, "{delta}");

    let delta = find_nearest_scan_theta(3.58f64.to_radians(), 170f64.to_radians()).to_degrees();
    assert!((delta - 6.42).abs() < 1e-4, "{delta}");

    let delta = find_nearest_scan_theta(4f64.to_radians(), 170f64.to_radians()).to_degrees();
    assert!((delta - 6.).abs() < 1e-4, "{delta}");

    let delta = find_nearest_scan_theta(2f64.to_radians(), 170f64.to_radians()).to_degrees();
    assert!((delta - 8.).abs() < 1e-4, "{delta}");

    let delta = find_nearest_scan_theta(19f64.to_radians(), 155f64.to_radians()).to_degrees();
    assert!((delta - 6.).abs() < 1e-4, "{delta}");

    // Negative deltas
    let delta = find_nearest_scan_theta(10.74f64.to_radians(), 80f64.to_radians()).to_degrees();
    assert!((delta + 0.74).abs() < 1e-4, "{delta}");

    let delta = find_nearest_scan_theta(1f64.to_radians(), -175f64.to_radians()).to_degrees();
    assert!((delta + 6.).abs() < 1e-4, "{delta}");

    let delta = find_nearest_scan_theta(3.58f64.to_radians(), -170f64.to_radians()).to_degrees();
    assert!((delta + 13.58).abs() < 1e-4, "{delta}");

    // Sign unalgined
    let delta = find_nearest_scan_theta(-5f64.to_radians(), -80f64.to_radians()).to_degrees();
    assert!((delta + 5.).abs() < 1e-4, "{delta}");

    let delta = find_nearest_scan_theta(5f64.to_radians(), 80f64.to_radians()).to_degrees();
    assert!((delta - 5.).abs() < 1e-4, "{delta}");
  }
}
