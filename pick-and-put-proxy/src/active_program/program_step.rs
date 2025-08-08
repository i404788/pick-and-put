use nalgebra::Matrix3;

use crate::*;

#[derive(Debug, Clone, serde::Deserialize, serde::Serialize)]
#[serde(tag = "type")]
#[qubit::ts]
pub enum ActiveProgramStep {
  HeadMoveTo(head::HeadMoveTo),
  PlaceDown(pickplace::PlaceDown),
  PickUp(pickplace::Pickup),
  ScanNozzle {
    nozzle_id: u8,
    capture_args: camera::CaptureArgs,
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
      ActiveProgramStep::PlaceDown(args) => {
        let matrix_pcb = active.matrix_pcb.unwrap_or_else(|| {
          log::warn!("No PCB matrix set, using identity matrix");
          Matrix3::identity()
        });

        let matrix_nozzle = active
          .matrix_nozzles
          .get(&args.nozzle_id)
          .cloned()
          .unwrap_or_else(|| {
            log::warn!("No nozzle matrix set, using identity matrix");
            Matrix3::identity()
          });

        println!("Placing down with nozzle matrix: {matrix_nozzle} and PCB matrix: {matrix_pcb}");
        println!(
          "From {:#?} to {:#?}",
          args.clone(),
          args
            .clone()
            .with_matrix(&matrix_nozzle)
            .with_matrix(&matrix_pcb)
        );

        pickplace::placedown(&(*args).with_matrix(&matrix_nozzle).with_matrix(&matrix_pcb)).await?;
        Ok(StepResult::Ok)
      }

      ActiveProgramStep::PickUp(args) => {
        pickplace::pickup(args).await?;
        Ok(StepResult::Ok)
      }

      ActiveProgramStep::ScanNozzle {
        nozzle_id,
        capture_args,
      } => {
        let scanned = nozzle::nozzle_scan(*nozzle_id, CameraSide::Back, *capture_args).await?;
        let Some(matrix) = scanned else {
          log::warn!("Nozzle {nozzle_id} scan failed, no component found");
          return Ok(StepResult::MissingComponent);
        };

        log::warn!("Nozzle {nozzle_id} matrix: {matrix}");
        active.matrix_nozzles.insert(*nozzle_id, matrix);
        Ok(StepResult::Ok)
      }
    }
  }
}
