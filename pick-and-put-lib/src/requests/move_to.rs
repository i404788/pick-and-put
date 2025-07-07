#[derive(Debug, Clone, Copy, serde::Deserialize, serde::Serialize)]
#[cfg_attr(feature = "wasm", wasm_bindgen::prelude::wasm_bindgen)]
pub struct HeadMoveTo {
  pub x: f32,
  pub y: f32,
  pub speed: f32,
  pub acceleration: f32,
}

impl HeadMoveTo {
  pub fn xy(x: f32, y: f32) -> Self {
    Self {
      x,
      y,
      ..Default::default()
    }
  }
}

impl Default for HeadMoveTo {
  fn default() -> Self {
    Self {
      x: 0.0,
      y: 0.0,
      speed: 150.0,
      acceleration: 1500.0,
    }
  }
}
