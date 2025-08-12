use nalgebra::Matrix3;
use pick_and_put_lib::computer_vision::AngledRect;

use crate::{nozzle::NozzleScanResult, *};

#[derive(Debug, Clone, serde::Deserialize, serde::Serialize)]
#[serde(tag = "type")]
#[qubit::ts]
pub enum ActiveProgramStep {
  HeadMoveTo(head::HeadMoveTo),
  PickUp(pickplace::Pickup),

  PlaceDown {
    nozzle_id: u8,
    pcb_x: f32,
    pcb_y: f32,
    rotation: Option<f32>,
    z: Option<i16>,
  },
  ScanNozzle {
    nozzle_id: u8,
    capture_args: camera::CaptureArgs,
    side: camera::CameraSide,
  },
}

pub enum StepResult {
  Ok,
  MissingComponent,
}

impl ActiveProgramStep {
  pub async fn run(&self, active: &mut super::ActiveProgram) -> crate::Result<StepResult> {
    match self {
      ActiveProgramStep::HeadMoveTo(args) => {
        head::move_and_wait(args).await?;
        Ok(StepResult::Ok)
      }
      ActiveProgramStep::PlaceDown {
        nozzle_id,
        pcb_x,
        pcb_y,
        rotation,
        z,
      } => {
        let matrix_pcb = active.matrix_pcb.unwrap_or_else(|| {
          log::warn!("No PCB matrix set, using identity matrix");
          Matrix3::identity()
        });

        let rect_nozzle = active
          .matrix_nozzles
          .get(nozzle_id)
          .cloned()
          .unwrap_or_else(|| {
            log::warn!("No nozzle matrix set, using identity matrix");
            NozzleScanResult::identity()
          });

        let point = nalgebra::Point2::new(*pcb_x, *pcb_y);
        println!("original: {point:?}");
        let point = matrix_pcb.transform_point(&point);
        println!("+ matrix pcb   : {point:?}");
        let point = rect_nozzle.offset_point(point);
        println!("+ matrix nozzle: {point:?}");
        let rotation = rotation.unwrap_or(0.0) - rect_nozzle.angle_degrees;

        let (x, y) = crate::position::Position::OnPcb {
          x: point.x,
          y: point.y,
          pcb_width: active.program.board_size.0,
          pcb_height: active.program.board_size.1,
        }
        .into_xy()?;

        pickplace::placedown(&pickplace::PlaceDown {
          nozzle_id: *nozzle_id,
          to: pickplace::PlacedownTo::Place {
            x,
            y,
            z: *z,
            rotation: Some(rotation),
          },
        })
        .await?;
        Ok(StepResult::Ok)
      }

      ActiveProgramStep::PickUp(args) => {
        pickplace::pickup(args).await?;
        Ok(StepResult::Ok)
      }

      ActiveProgramStep::ScanNozzle {
        nozzle_id,
        capture_args,
        side,
      } => {
        let scanned = nozzle::nozzle_scan(*nozzle_id, *side, *capture_args).await?;
        let Some(offsets) = scanned else {
          log::warn!("Nozzle {nozzle_id} scan failed, no component found");
          return Ok(StepResult::MissingComponent);
        };

        active.matrix_nozzles.insert(*nozzle_id, offsets);
        Ok(StepResult::Ok)
      }
    }
  }
}
