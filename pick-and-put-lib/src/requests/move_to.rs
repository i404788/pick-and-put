#[derive(Debug, Clone, Copy, serde::Deserialize, serde::Serialize)]
#[cfg_attr(feature = "wasm", wasm_bindgen::prelude::wasm_bindgen)]
pub struct HeadMoveTo {
  pub x: f32,
  pub y: f32,
  pub speed: f32,
  pub acceleration: f32,
}

#[cfg_attr(feature = "wasm", wasm_bindgen::prelude::wasm_bindgen)]
impl HeadMoveTo {
  #[cfg_attr(feature = "wasm", wasm_bindgen::prelude::wasm_bindgen(constructor))]
  pub fn new(x: f32, y: f32) -> Self {
    Self {
      x,
      y,
      ..Default::default()
    }
  }

  pub fn with_speed(mut self, speed: f32) -> Self {
    self.speed = speed;
    self
  }

  pub fn new_feeder(feeder_id: u32) -> Self {
    //
    // This is a placeholder implementation. The actual logic to determine the position
    // based on the feeder ID should be implemented here.
    Self {
      x: 0.0, // Replace with actual logic to get feeder X position
      y: 0.0, // Replace with actual logic to get feeder Y position
      speed: 150.0,
      acceleration: 1500.0,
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
