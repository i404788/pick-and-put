use std::collections::BTreeMap;
use std::f32::consts::PI;
use std::ops::{Add, Neg, RangeInclusive, Sub};

use nalgebra::{Matrix3, Vector2};
use protocol::neoden_k1830::move_nozzle::AirMode::Blow;

use crate::active_program::ActiveProgramNext;
use crate::active_program::active_program_run_contiues::take_running_continues;
use crate::database::{CompDef, DatabaseEntryDb, ProgramDefComp};
use crate::nozzle::get_nozzleman;
use crate::*;

#[derive(Debug, Clone, serde::Deserialize, serde::Serialize)]
#[serde(tag = "type")]
#[qubit::ts]
pub enum ActiveProgramStep {
  PickUpFeeder {
    nozzle_id: u8,
    feeder_id: u8,
    comp_def_id: uuid::Uuid,
  },

  PlaceDown {
    nozzle_id: u8,
    pcb_x: f32,
    pcb_y: f32,
    rotation: f32,
    comp_def_id: uuid::Uuid,
  },

  ScanNozzles {
    expected: BTreeMap<u8, ProgramDefComp>,
    capture_args: camera::CaptureArgs,
    side: camera::CameraSide,
  },
}

impl ActiveProgramStep {
  pub async fn run(
    &self,
    active: &mut super::ActiveProgram,
    current_index: usize,
  ) -> crate::Result<Option<ActiveProgramNext>> {
    match self {
      ActiveProgramStep::PlaceDown {
        nozzle_id,
        rotation,
        pcb_x,
        pcb_y,
        comp_def_id,
      } => {
        let comp_def = CompDef::db_get(comp_def_id)?;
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
          active_program::NozzleScan::default()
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
            z: Some((0.0 + comp_def.size_z.unwrap_or(0.0)) as i16 * 100),
            rotation: Some(scan.placement_angle - rotation_error.to_degrees()),
          },
        })
        .await?;

        if comp_def.feeder_params.is_none()
          || comp_def.feeder_params.unwrap().confirmed != Some(true)
        {
          let was_running_continues = take_running_continues().await;
          return Ok(Some(ActiveProgramNext::ConfirmPlacedComponent {
            placedown_step: current_index,
            comp_def_id: *comp_def_id,
            run_continues: was_running_continues,
          }));
        }

        Ok(None)
      }

      ActiveProgramStep::PickUpFeeder {
        feeder_id,
        nozzle_id,
        comp_def_id,
      } => {
        let comp_def = CompDef::db_get(comp_def_id)?;
        let from = pickplace::PickUpFrom::Feeder {
          feeder_id: *feeder_id,
          params: comp_def.feeder_params,
        };

        pickplace::pickup(&pickplace::Pickup {
          speed_prec: Some(active.speed_prec),
          nozzle_id: *nozzle_id,
          from,
        })
        .await?;

        Ok(None)
      }

      ActiveProgramStep::ScanNozzles {
        expected,
        capture_args,
        side,
        ..
      } => {
        let mut retry_steps = vec![];

        for (nozzle_id, program_comp) in expected {
          let comp_def = CompDef::db_get(&program_comp.id)?;

          let result = scan_single_nozzle(
            *nozzle_id,
            *side,
            *capture_args,
            &comp_def,
            active.speed_prec,
            program_comp.angle.unwrap_or(0.0),
          )
          .await?;

          if let Some(scan) = result {
            active.matrix_nozzles.insert(*nozzle_id, scan);
          } else {
            log::warn!("No component found for nozzle {nozzle_id} on side {side:?}");
            let retry_step_id = find_pickup_step(active, current_index, *nozzle_id).await?;
            retry_steps.push(retry_step_id);
          }
        }

        if retry_steps.is_empty() {
          Ok(None)
        } else {
          Ok(Some(ActiveProgramNext::RetrySteps {
            // Return to ME. To get scanned again.
            return_to: current_index,
            steps: retry_steps,
          }))
        }
      }
    }
  }
}

#[derive(Debug)]
pub struct RangeFieldF32<'a>(f32, &'a RangeInclusive<f32>);

impl<'a> RangeFieldF32<'a> {
  pub fn new(val: f32, range: &'a RangeInclusive<f32>) -> Self {
    Self(val, range).resolve_self()
  }

  #[inline]
  fn size(&self) -> f32 {
    -self.1.start() + self.1.end()
  }

  #[inline]
  fn resolve_self(mut self) -> Self {
    if self.0 < *self.1.start() {
      self.0 += (self.0 / self.size()).abs().ceil() * self.size();
    }

    if self.0 > *self.1.end() {
      self.0 -= (self.0 / self.size()).abs().ceil() * self.size();
    }

    self
  }

  #[inline]
  fn resolve(&self, mut val: f32) -> f32 {
    if val < *self.1.start() {
      val += (val / self.size()).abs().ceil() * self.size();
    }

    if val > *self.1.end() {
      val -= (val / self.size()).abs().ceil() * self.size();
    }

    val
  }
}

impl<'a> Add for RangeFieldF32<'a> {
  type Output = RangeFieldF32<'a>;

  fn add(self, rhs: Self) -> Self::Output {
    debug_assert!(
      std::ptr::eq(self.1, rhs.1),
      "FiniteField add not between equal fields"
    );

    let res = self.0 + rhs.0;
    let res = self.resolve(res);

    RangeFieldF32(res, self.1)
  }
}

impl<'a> Sub for RangeFieldF32<'a> {
  type Output = RangeFieldF32<'a>;

  fn sub(self, rhs: Self) -> Self::Output {
    debug_assert!(
      std::ptr::eq(self.1, rhs.1),
      "FiniteField add not between equal fields"
    );

    let res = self.0 - rhs.0;
    let res = self.resolve(res);

    RangeFieldF32(res, self.1)
  }
}

impl<'a> Neg for RangeFieldF32<'a> {
  type Output = RangeFieldF32<'a>;

  fn neg(self) -> Self::Output {
    RangeFieldF32::new(-self.0, self.1)
  }
}

impl<'a> From<RangeFieldF32<'a>> for f32 {
  fn from(value: RangeFieldF32<'a>) -> Self {
    value.0
  }
}

/// In radians
fn find_nearest_scan_theta(scan_angle: f32, placement_angle: f32) -> f32 {
  let field = -(PI / 4.0)..=(PI / 4.0);

  let scan_angle = RangeFieldF32::new(scan_angle, &field);
  let placement_angle = RangeFieldF32::new(placement_angle, &field);
  println!("scan {scan_angle:?} {placement_angle:?}");

  // Negative scan angle since it's inverted compared to placement angle
  (-scan_angle - placement_angle).into()
}

async fn find_pickup_step(
  active: &mut super::ActiveProgram,
  current_index: usize,
  nozzle_id: u8,
) -> crate::Result<usize> {
  active
    .steps[0..current_index]
    .iter()
    .rev()
    // TODO: Or Tray
    .position(|s| matches!(s, ActiveProgramStep::PickUpFeeder { nozzle_id: nzid, .. } if nzid == &nozzle_id))
    .map(|pos| current_index - pos - 1) // We reversed this iter so we need to apply that to the result.
    .ok_or(PnpError::UnexpectedError(format!(
      "No pickup step for nozzle {nozzle_id} after align"
    )))
}

async fn scan_single_nozzle(
  nozzle_id: u8,
  side: camera::CameraSide,
  args: camera::CaptureArgs,
  comp_def: &database::CompDef,
  speed_prec: f32,
  placement_angle: f32,
) -> crate::Result<Option<super::NozzleScan>> {
  use image::{DynamicImage, Rgba};
  use pick_and_put_lib::computer_vision::find_bounding_rect;

  let nozzleman = get_nozzleman().await;

  nozzleman
    .rotate_nozzle(nozzle_id, placement_angle, None, None)
    .await?;

  nozzleman.wait_for_idle().await?;

  let gray_img = camera::capture_nozzle(nozzle_id, side, args, speed_prec).await?;

  let img_width = gray_img.width() as f32;
  let img_height = gray_img.height() as f32;
  let dyn_img: DynamicImage = gray_img.clone().into();

  let Some(rect) = find_bounding_rect(&gray_img.into()) else {
    format_aplog!("Scanned nozzle {nozzle_id} on {side:?} no component")
      .with_image_marked(dyn_img, "empty")
      .publish();

    return Ok(None);
  };

  if comp_def.size_x.is_some() && comp_def.size_y.is_some() {
    let got_w = px_to_mm(rect.width(), CameraSide::Back);
    let got_h = px_to_mm(rect.height(), CameraSide::Back);
    let exp_w = comp_def.size_x.unwrap();
    let exp_h = comp_def.size_y.unwrap();
    let t = 0.50; // Tolerance

    let vertically = (got_w - exp_w).abs() < t && (got_h - exp_h).abs() < t;
    let horizontally = (got_w - exp_h).abs() < t && (got_h - exp_w).abs() < t;

    // Check if dimensions are within tolerance
    // Sometimes the gotten w is actually the height, so check both ways
    if !vertically && !horizontally {
      format_aplog!(
      "Scanned nozzle {nozzle_id} on {side:?} but component size mismatch\n  {got_w:.2} x {got_h:.2} vs expected {exp_w:.2} x {exp_h:.2}"
    )
    .with_image(dyn_img)
    .with_drawn(|img| {
      use imageproc::drawing::*;
      draw_hollow_polygon_mut(img, &rect.polygon(), Rgba([255, 0, 0, 255]));
    })
    .publish();

      get_nozzleman()
        .await
        .set_air_control(nozzle_id, Blow)
        .await?;

      return Ok(None);
    }
  }

  let center = rect.center();
  let scanned_x = px_to_mm(center.x - img_width / 2.0, CameraSide::Back);
  let scanned_y = px_to_mm(center.y - img_height / 2.0, CameraSide::Back);
  let scanned_angle = rect.rotation();

  format_aplog!("Scanned nozzle {nozzle_id} on {side:?}\nwith component ({scanned_x:.2}, {scanned_y:.2} {scanned_angle:.0}°)")
    .with_image_marked(dyn_img, format!("size: {:.2}x{:.2}", px_to_mm(rect.width(), side), px_to_mm(rect.height(), side)))
    .with_crosshair()
    .with_drawn(|img| {
      use imageproc::drawing::*;
      draw_hollow_polygon_mut(img, &rect.polygon(), Rgba([255, 0, 0, 255]));
      draw_cross_mut(img, Rgba([0, 255, 0, 255]), img.height() as i32 / 2, img.width() as i32 / 2);
    })
    .publish();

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

    format_aplog!(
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
    scanned_x,
    scanned_y,
    scanned_angle,
    placement_angle,
  }))
}

#[cfg(test)]
mod test {
  use super::*;

  #[test]
  pub fn test_nearest_scan_theta() {
    // Positive deltas
    let delta = find_nearest_scan_theta(19f32.to_radians(), 155f32.to_radians()).to_degrees();
    assert!((delta - 6.).abs() < 1e-4, "{delta}");

    let delta = find_nearest_scan_theta(25f32.to_radians(), 155f32.to_radians()).to_degrees();
    assert!(delta.abs() < 1e-4, "{delta}");

    let delta = find_nearest_scan_theta(-13f32.to_radians(), -175f32.to_radians()).to_degrees();
    assert!((delta - 8.).abs() < 1e-4, "{delta}");

    let delta = find_nearest_scan_theta(3.58f32.to_radians(), 170f32.to_radians()).to_degrees();
    assert!((delta - 6.42).abs() < 1e-4, "{delta}");

    let delta = find_nearest_scan_theta(4f32.to_radians(), 170f32.to_radians()).to_degrees();
    assert!((delta - 6.).abs() < 1e-4, "{delta}");

    let delta = find_nearest_scan_theta(2f32.to_radians(), 170f32.to_radians()).to_degrees();
    assert!((delta - 8.).abs() < 1e-4, "{delta}");

    let delta = find_nearest_scan_theta(19f32.to_radians(), 155f32.to_radians()).to_degrees();
    assert!((delta - 6.).abs() < 1e-4, "{delta}");

    // Negative deltas
    let delta = find_nearest_scan_theta(10.74f32.to_radians(), 80f32.to_radians()).to_degrees();
    assert!((delta + 0.74).abs() < 1e-4, "{delta}");

    let delta = find_nearest_scan_theta(1f32.to_radians(), -175f32.to_radians()).to_degrees();
    assert!((delta + 6.).abs() < 1e-4, "{delta}");

    let delta = find_nearest_scan_theta(3.58f32.to_radians(), -170f32.to_radians()).to_degrees();
    assert!((delta + 13.58).abs() < 1e-4, "{delta}");

    // Sign unalgined
    let delta = find_nearest_scan_theta(-5f32.to_radians(), -80f32.to_radians()).to_degrees();
    assert!((delta + 5.).abs() < 1e-4, "{delta}");

    let delta = find_nearest_scan_theta(5f32.to_radians(), 80f32.to_radians()).to_degrees();
    assert!((delta - 5.).abs() < 1e-4, "{delta}");
  }
}
