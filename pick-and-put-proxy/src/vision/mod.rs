mod detect_matrix;
mod fiducial_zero;

pub use detect_matrix::*;
pub use fiducial_zero::*;

use crate::{CameraSide, px_to_mm};

pub struct CenteredPxPoint {
  pub x: f32,
  pub y: f32,
  pub side: CameraSide,
}

impl CenteredPxPoint {
  pub fn from_topleft(x: f32, y: f32, width: f32, height: f32, side: CameraSide) -> Self {
    CenteredPxPoint {
      x: x - width / 2.0,
      y: y - height / 2.0,
      side,
    }
  }

  pub fn x_mm(&self) -> f32 {
    -px_to_mm(self.x, self.side)
  }

  pub fn y_mm(&self) -> f32 {
    px_to_mm(self.y, self.side)
  }
}
