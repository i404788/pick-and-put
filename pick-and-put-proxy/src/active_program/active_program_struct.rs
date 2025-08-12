use std::collections::BTreeMap;

use nalgebra::Matrix3;
use pick_and_put_lib::computer_vision::AngledRect;

use crate::{database::ProgramDef, nozzle::NozzleScanResult};

use super::ActiveProgramStep;

#[derive(Debug, Clone, serde::Serialize)]
#[serde(rename_all = "camelCase")]
#[qubit::ts]
pub struct ActiveProgram {
  pub program: ProgramDef,

  /// How many boards were finished of this program.
  pub finished: usize,

  /// How many total boards were requested for this program.
  pub total_requested: usize,

  /// The current step in the program.
  pub next: ActiveProgramNext,

  /// The compiled list of steps in the program.
  /// This is computed from the program definition and which feeder are loaded into the machine.
  pub steps: Vec<ActiveProgramStep>,

  /// If true, the program will continue to run after the current board is finished.
  pub run_continues: bool,

  /// If a continuous run cycle has errored, this will contain the error message.
  pub run_error: Option<String>,

  /// The offsets matrix for each nozzle that was scanned.
  #[serde(skip)]
  pub matrix_nozzles: BTreeMap<u8, NozzleScanResult>,

  /// The offsets matrix that has been calculated for the current board.
  #[serde(skip)]
  pub matrix_pcb: Option<Matrix3<f32>>,
}

#[derive(Default, Debug, Clone, serde::Deserialize, serde::Serialize)]
#[serde(tag = "type")]
#[qubit::ts]
pub enum ActiveProgramNext {
  #[default]
  Initialize,

  ConveyerMove,
  RealignCurrent,

  DetectMatrix,

  Step {
    step: usize,
  },

  /// Confirm the just placed component.
  /// This happens when the previous step is a PlaceDown step and the component has never been placed before.
  ConfirmPlacedComponent,

  RetryStep {
    step: usize,
    return_to: usize,
  },
}
