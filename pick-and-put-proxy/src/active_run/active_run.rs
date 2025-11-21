use std::collections::BTreeMap;

use nalgebra::Matrix3;

use super::active_run_next::ActiveRunNext;
use crate::database::ProgramDef;

use super::ActiveRunStep;

#[derive(Debug, Clone, serde::Serialize)]
#[serde(rename_all = "camelCase")]
#[qubit::ts]
pub struct ActiveRun {
  /// The program that is currently running.
  pub program: ProgramDef,

  /// How many boards were finished of this program.
  pub finished: usize,

  /// How many total boards were requested for this program.
  pub total_requested: usize,

  /// The current step in the program.
  pub next: ActiveRunNext,

  /// The compiled list of steps in the program.
  /// This is computed from the program definition and which feeder are loaded into the machine.
  pub steps: Vec<ActiveRunStep>,

  /// Wether to run the program continues.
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
  pub matrix_pcb: Option<Matrix3<f64>>,
}

impl ActiveRun {
  /// Applied the `rotate_90` to the board size.
  /// This is used to get the correct dimensions for the PCB when it is rotated.
  pub fn board_size_transformed(&self) -> (f64, f64) {
    if self.rotate_90 {
      (
        self.program.board_size.1 as f64,
        self.program.board_size.0 as f64,
      )
    } else {
      (
        self.program.board_size.0 as f64,
        self.program.board_size.1 as f64,
      )
    }
  }
}

#[qubit::ts]
#[derive(Default, Debug, Clone, serde::Deserialize, serde::Serialize)]
pub struct NozzleScan {
  pub nozzle_id: u8,

  /// How much the component is offset x
  pub scanned_x: f64,
  /// How much the component is offset y
  pub scanned_y: f64,
  /// How much the component is angled
  pub scanned_angle: f64,

  /// The placement angle
  pub placement_angle: f64,
}

impl NozzleScan {
  pub fn vector2(&self) -> nalgebra::Vector2<f64> {
    nalgebra::Vector2::new(self.scanned_x, self.scanned_y)
  }

  pub fn rotation_matrix(&self) -> nalgebra::Matrix2<f64> {
    let angle_rad = self.rotation().to_radians();
    let cos = angle_rad.cos();
    let sin = angle_rad.sin();

    nalgebra::Matrix2::new(cos, -sin, sin, cos).transpose()
  }

  /// Final rotation with offset added.
  pub fn rotation(&self) -> f64 {
    self.placement_angle - self.scanned_angle
  }

  #[rustfmt::skip]
  pub fn homogeneous_matrix(&self) -> nalgebra::Matrix3<f64> {
    let angle_rad = self.rotation().to_radians();

  nalgebra::Matrix3::new_rotation(angle_rad).prepend_translation(
      &nalgebra::Vector2::new(-self.scanned_x, -self.scanned_y)
    )
  }
}

#[derive(Debug, Clone, serde::Deserialize, serde::Serialize)]
#[serde(rename_all = "camelCase")]
#[qubit::ts]
pub enum ActiveRunContinues {
  CompleteAll,
  CompleteOne,
  Step(usize),
  Errored(String),
  None,
}

impl ActiveRunContinues {
  pub fn is_none(&self) -> bool {
    matches!(self, Self::None | Self::Errored(_))
  }
}
