#[derive(Debug, Clone, serde::Deserialize, serde::Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub struct MoveTo {
  pub x: f32,
  pub y: f32,
  pub speed: f32,
  pub acceleration: f32,
}

impl MoveTo {
  pub fn xy(x: f32, y: f32) -> Self {
    Self {
      x,
      y,
      ..Default::default()
    }
  }

  pub fn xy_nozzle(x: f32, y: f32, nozzle: u8) -> Self {
    Self {
      x,
      y: y - (nozzle as f32 * 10.0), // Adjust y based on nozzle index
      speed: 100.0,
      acceleration: 1000.0,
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
    }
  }
}
