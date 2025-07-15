#[cfg(feature = "wasm")]
use wasm_bindgen::prelude::*;

#[derive(Default, Debug, Clone, Copy, serde::Deserialize, serde::Serialize)]
pub enum HeadAlign {
  #[default]
  Center,
  CamLeft,
  CamRight,
  Nozzle(u8),
}

#[derive(Debug, Clone, Copy, serde::Deserialize, serde::Serialize)]
#[cfg_attr(feature = "wasm", wasm_bindgen)]
pub struct HeadMoveTo {
  pub x: f32,
  pub y: f32,
  pub speed: f32,
  pub acceleration: f32,

  #[cfg_attr(feature = "wasm", wasm_bindgen(skip))]
  pub align: HeadAlign,
}

#[cfg_attr(feature = "wasm", wasm_bindgen)]
impl HeadMoveTo {
  #[cfg_attr(feature = "wasm", wasm_bindgen(constructor))]
  pub fn new(x: f32, y: f32) -> Self {
    Self {
      x,
      y,
      ..Default::default()
    }
  }

  pub fn with_nozzle(mut self, nozzle_id: u8) -> Self {
    self.align = HeadAlign::Nozzle(nozzle_id);
    self
  }

  pub fn with_camera_left(mut self) -> Self {
    self.align = HeadAlign::CamLeft;
    self
  }

  pub fn with_camera_right(mut self) -> Self {
    self.align = HeadAlign::CamRight;
    self
  }

  pub fn with_speed(mut self, speed: f32) -> Self {
    self.speed = speed;
    self
  }
}

impl Default for HeadMoveTo {
  fn default() -> Self {
    Self {
      x: 0.0,
      y: 0.0,
      speed: 150.0,
      acceleration: 1500.0,
      align: Default::default(),
    }
  }
}
