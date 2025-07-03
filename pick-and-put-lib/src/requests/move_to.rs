#[derive(Debug, Clone, serde::Deserialize, serde::Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub struct MoveTo {
  pub x: f32,
  pub y: f32,
  pub speed: f32,
  pub acceleration: f32,
  pub wait_until: bool,
}

impl MoveTo {
  pub fn xy(x: f32, y: f32) -> Self {
    Self {
      x,
      y,
      ..Default::default()
    }
  }

  pub fn xy_wait(x: f32, y: f32) -> Self {
    Self {
      x,
      y,
      wait_until: true,
      ..Default::default()
    }
  }
}

impl From<MoveTo> for super::Request {
  fn from(val: MoveTo) -> Self {
    Self::MoveTo(val)
  }
}

impl Default for MoveTo {
  fn default() -> Self {
    Self {
      x: 0.0,
      y: 0.0,
      speed: 150.0,
      acceleration: 1500.0,
      wait_until: false,
    }
  }
}
