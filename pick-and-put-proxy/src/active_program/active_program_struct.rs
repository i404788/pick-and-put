use std::collections::BTreeMap;

use nalgebra::Matrix3;
use pick_and_put_lib::kicad::KicadPcbFile;

use crate::database::ProgramDef;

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
  pub run_continues: RunContinuesUntil,

  /// If a continuous run cycle has errored, this will contain the error message.
  pub run_error: Option<String>,

  /// Wether we rotated the board 90 degrees.
  pub rotate_90: bool,

  /// What speed precision to multiply with.
  /// 100% (1) is normal speed
  pub speed_prec: f32,

  /// The offsets matrix for each nozzle that was scanned.
  #[serde(skip)]
  pub matrix_nozzles: BTreeMap<u8, NozzleScan>,

  /// The offsets matrix that has been calculated for the current board.
  #[serde(skip)]
  pub matrix_pcb: Option<Matrix3<f32>>,
}

impl ActiveProgram {
  /// Applied the `rotate_90` to the board size.
  /// This is used to get the correct dimensions for the PCB when it is rotated.
  pub fn board_size_transformed(&self) -> (f32, f32) {
    if self.rotate_90 {
      (self.program.board_size.1, self.program.board_size.0)
    } else {
      self.program.board_size
    }
  }
}

#[qubit::ts]
#[derive(Default, Debug, Clone, serde::Deserialize, serde::Serialize)]
pub struct NozzleScan {
  /// How much the component is offset x
  pub scanned_x: f32,
  /// How much the component is offset y
  pub scanned_y: f32,
  /// How much the component is angled
  pub scanned_angle: f32,

  /// The placement angle
  pub placement_angle: f32,
}

impl NozzleScan {
  pub fn vector2(&self) -> nalgebra::Vector2<f32> {
    nalgebra::Vector2::new(self.scanned_x, self.scanned_y)
  }

  pub fn rotation_matrix(&self) -> nalgebra::Matrix2<f32> {
    let angle_rad = (self.scanned_angle - self.placement_angle).to_radians();
    let cos = angle_rad.cos();
    let sin = angle_rad.sin();

    nalgebra::Matrix2::new(cos, -sin, sin, cos)
  }

  #[rustfmt::skip]
  pub fn homogeneous_matrix(&self) -> nalgebra::Matrix3<f32> {
    let angle_rad = (self.scanned_angle - self.placement_angle).to_radians();
    let cos = angle_rad.cos();
    let sin = angle_rad.sin();

    nalgebra::Matrix3::new(
      cos, -sin, self.scanned_x,
      sin, cos, self.scanned_y,
      0.0, 0.0, 1.0
    )
  }
}

#[derive(Debug, Clone, Copy, serde::Deserialize, serde::Serialize)]
#[serde(rename_all = "camelCase")]
#[qubit::ts]
pub enum RunContinuesUntil {
  CompleteAll,
  CompleteOne,
  Step(usize),
  None,
}

impl RunContinuesUntil {
  pub fn is_none(&self) -> bool {
    matches!(self, RunContinuesUntil::None)
  }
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
  ConfirmPlacedComponent {
    /// The component definition ID that was placed.
    comp_def_id: uuid::Uuid,
    /// Which step it was that placed the component.
    placedown_step: usize,
    /// Wether this step was interrupting a continuous run.
    run_continues: RunContinuesUntil,
  },

  /// Retries a slice of the steps.
  /// This will happen after NozzlesScan when one or more nozzles failed to detect the component.
  /// The `return_to` most likely points to the NozzlesScan step itself so the scan can be repeated.
  RetrySteps {
    steps: Vec<usize>,
    return_to: usize,
  },
}
