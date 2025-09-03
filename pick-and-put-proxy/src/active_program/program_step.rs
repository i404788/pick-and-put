use std::collections::BTreeMap;

use nalgebra::Matrix3;

use crate::active_program::ActiveProgramNext;
use crate::database::{CompDef, DatabaseEntryDb, ProgramDefComp};
use crate::nozzle::NozzleRotate;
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
    rotation: Option<f32>,
    z: Option<i16>,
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
        z,
        comp_def_id,
      } => {
        let matrix_pcb = active.matrix_pcb.unwrap_or_else(|| {
          log::warn!("No PCB matrix set, using identity matrix");
          Matrix3::identity()
        });

        let rect_nozzle = active.matrix_nozzles.remove(nozzle_id).unwrap_or_else(|| {
          log::warn!("No nozzle matrix set, using identity matrix");
          active_program::NozzleScan::default()
        });

        let point = nalgebra::Point2::new(*pcb_x, *pcb_y);
        println!("original: {point:?}");
        let point = matrix_pcb.transform_point(&point);
        println!("+ matrix pcb   : {point:?}");
        let rot_offset = rect_nozzle.rotation_matrix() * -rect_nozzle.vector2();
        let point = point + rot_offset;
        println!("+ matrix nozzle: {point:?}");

        // We rotate in the nozzle scan step. However, let's rotate back when we can.
        let rotation = rotation.unwrap_or(0.0) - rect_nozzle.offset_angle;

        let (pcb_width, pcb_height) = active.board_size_transformed();
        let (x, y) = crate::position::Position::OnPcb {
          x: point.x,
          y: point.y,
          pcb_width,
          pcb_height,
        }
        .into_xy()?;

        pickplace::placedown(&pickplace::PlaceDown {
          nozzle_id: *nozzle_id,
          speed_prec: Some(active.speed_prec),
          to: pickplace::PlacedownTo::Place {
            x,
            y,
            z: *z,
            rotation: None,
          },
        })
        .await?;

        nozzle::rotate(&NozzleRotate::zero(*nozzle_id).with_speed_prec(active.speed_prec)).await?;

        let comp_def = CompDef::db_get(comp_def_id)?;
        if comp_def.feeder_params.is_none()
          || comp_def.feeder_params.unwrap().confirmed != Some(true)
        {
          let was_running_continues = active.run_continues;
          active.run_continues = super::RunContinuesUntil::None;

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
            let rotation = program_comp.angle.unwrap_or(0.0) - scan.offset_angle;
            nozzle::rotate(
              &NozzleRotate::new(*nozzle_id, rotation).with_speed_prec(active.speed_prec),
            )
            .await?;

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
  use image::{DynamicImage, GrayImage, Rgba};
  use pick_and_put_lib::computer_vision::find_bounding_rect;

  let gray_img: GrayImage = camera::capture_nozzle(nozzle_id, side, args, speed_prec)
    .await?
    .try_into()?;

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
    let width = px_to_mm(rect.width(), CameraSide::Back);
    let height = px_to_mm(rect.height(), CameraSide::Back);

    if (width - comp_def.size_x.unwrap()).abs() > 0.5
      || (height - comp_def.size_y.unwrap()).abs() > 0.5
    {
      format_aplog!(
      "Scanned nozzle {nozzle_id} on {side:?} but component size mismatch\n  {} x {} vs expected {} x {}",
      rect.width(),
      rect.height(),
      comp_def.size_x.unwrap_or(0.0),
      comp_def.size_y.unwrap_or(0.0)
    )
    .with_image(dyn_img)
    .with_drawn(|img| {
      use imageproc::drawing::*;
      draw_hollow_polygon_mut(img, &rect.polygon(), Rgba([255, 0, 0, 255]));
    })
    .publish();

      nozzle::action(nozzle_id, &nozzle::NozzleAction::Blow).await?;
      // pickplace::placedown(&pickplace::PlaceDown {
      //   nozzle_id,
      //   to: pickplace::PlacedownTo::Waste,
      // })
      // .await?;

      return Ok(None);
    }
  }

  let center_comp = rect.center();

  let (offset_x, offset_y, offset_angle) = if matches!(side, CameraSide::Front) {
    let x = px_to_mm(center_comp.x - img_width / 2.0, CameraSide::Front);
    let y = -px_to_mm(center_comp.y - img_height / 2.0, CameraSide::Front) * 10.0;
    let angle = rect.rotation();
    (x, y, angle)
  } else if matches!(side, CameraSide::Back) {
    let x = px_to_mm(center_comp.x - img_width / 2.0, CameraSide::Back);
    let y = px_to_mm(center_comp.y - img_height / 2.0, CameraSide::Back);
    let angle = -rect.rotation();
    (x, y, angle)
  } else {
    unreachable!()
  };

  format_aplog!("Scanned nozzle {nozzle_id} on {side:?}\nwith component ({offset_x}, {offset_y} {offset_angle}°)")
    .with_image_marked(dyn_img, format!("{} degrees {}x{}", rect.rotation(), px_to_mm(rect.width(), side), px_to_mm(rect.height(), side)))
    .with_drawn(|img| {
      use imageproc::drawing::*;
      draw_hollow_polygon_mut(img, &rect.polygon(), Rgba([255, 0, 0, 255]));
      draw_cross_mut(img, Rgba([0, 255, 0, 255]), img.height() as i32 / 2, img.width() as i32 / 2);
    })
    .publish();

  Ok(Some(super::NozzleScan {
    offset_x,
    offset_y,
    offset_angle,
    placement_angle,
  }))
}
