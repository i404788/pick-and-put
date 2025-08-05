use crate::{database::ProgramDef, vision::OffsetMatrix};

use super::ProgramStep;

#[derive(Debug, Clone, serde::Serialize)]
#[qubit::ts]
pub struct ActiveProgram {
  pub program: ProgramDef,

  /// How many boards were finished of this program.
  pub finished: usize,

  /// How many total boards were requested for this program.
  pub total_requested: usize,

  /// The current step in the program.
  pub step: ActiveProgramStep,

  /// The compiled list of steps in the program.
  /// This is computed from the program definition and which feeder are loaded into the machine.
  pub steps: Vec<ProgramStep>,

  /// The offsets matrix that has been calculated for the current board.
  pub matrix: Option<OffsetMatrix>,
}

#[derive(Default, Debug, Clone, serde::Deserialize, serde::Serialize)]
#[qubit::ts]
pub enum ActiveProgramStep {
  #[default]
  Initialize,

  ConveyerMove,
  DetectMatrix,
  Step(usize),
}
