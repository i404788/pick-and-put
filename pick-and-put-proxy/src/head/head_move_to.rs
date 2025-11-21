use protocol::neoden_k1830::move_xy::Waypoint;

use crate::{PnpError, ensure, head::get_aligned_xy};

#[qubit::ts]
#[derive(Default, Debug, Clone, Copy, serde::Deserialize, serde::Serialize)]
pub enum Align {
  #[default]
  Center,
  CamLeft,
  CamRight,
  Nozzle(u8),
}

#[qubit::ts(optional_fields)]
#[derive(Default, Debug, Clone, Copy, serde::Deserialize, serde::Serialize)]
pub struct HeadMoveTo {
  pub x: f64,
  pub y: f64,
  pub align: Align,
  pub speed: Option<f32>,
  pub acceleration: Option<f32>,
}

impl TryFrom<HeadMoveTo> for Waypoint {
  type Error = PnpError;
  fn try_from(value: HeadMoveTo) -> Result<Self, Self::Error> {
    let (x, y) = get_aligned_xy(value.x, value.y, &value.align)?;
    ensure!(ARG, y >= 0.0, "Y must be non-negative (got: {y})");
    ensure!(ARG, y <= 600.0, "Y must be no more than 600.0 (got {y})");
    ensure!(ARG, x >= 0.0, "X must be non-negative (got: {x})");
    ensure!(ARG, x <= 616.0, "X must be no more than 616.0 (got {x})");
    let mut cmd = Waypoint::new(x as f32, y as f32);
    if let Some(speed) = value.speed {
      cmd = cmd.with_speed(speed);
    }

    if let Some(accel) = value.acceleration {
      cmd = cmd.with_accel(accel)
    }
    Ok(cmd)
  }
}

impl HeadMoveTo {
  pub const BASE_SPEED: f32 = 300.0;
  pub const BASE_ACCEL: f32 = 1000.0;

  pub fn new(x: f64, y: f64, align: Align) -> Self {
    Self {
      x,
      y,
      align,
      ..Default::default()
    }
  }

  pub fn new_center(x: f64, y: f64) -> Self {
    Self {
      x,
      y,
      align: Align::Center,
      ..Default::default()
    }
  }

  pub fn with_speed_prec(mut self, prec: f32) -> Self {
    let prec = prec.clamp(0.0, 8.0);

    self.speed = Some(Self::BASE_SPEED * prec);
    self.acceleration = Some(Self::BASE_ACCEL * prec);

    self
  }

  pub fn new_nozzle(x: f64, y: f64, nozzle: u8) -> Self {
    Self {
      x,
      y,
      align: Align::Nozzle(nozzle),
      ..Default::default()
    }
  }

  pub fn with_speed(mut self, speed: f32) -> Self {
    self.speed = Some(speed);
    self
  }

  pub fn with_accel(mut self, acceleration: f32) -> Self {
    self.acceleration = Some(acceleration);
    self
  }

  // pub fn with_matrix(mut self, matrix: &nalgebra::Matrix3<f64>) -> Self {
  //   let point = nalgebra::Point2::new(self.x, self.y);
  //   let transformed_point = matrix.transform_point(&point);
  //   self.x = transformed_point.x;
  //   self.y = transformed_point.y;
  //   self
  // }
}
