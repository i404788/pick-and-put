#[derive(Debug, Clone, Copy, serde::Deserialize, serde::Serialize)]
#[cfg_attr(feature = "wasm", wasm_bindgen::prelude::wasm_bindgen)]
pub struct PickUpFromFeeder {
  pub nozzle_id: u8,
  pub feeder_id: u8,
  pub offset_x: f32,
  pub offset_y: f32,
  pub nozzle_up_speed: u8,
  pub nozzle_down_speed: u8,
}

#[cfg_attr(feature = "wasm", wasm_bindgen::prelude::wasm_bindgen)]
impl PickUpFromFeeder {
  #[cfg_attr(feature = "wasm", wasm_bindgen::prelude::wasm_bindgen(constructor))]
  pub fn new(nozzle_id: u8, feeder_id: u8) -> Self {
    Self {
      nozzle_id,
      feeder_id,
      ..Default::default()
    }
  }
}

impl Default for PickUpFromFeeder {
  fn default() -> Self {
    Self {
      nozzle_id: 0,
      feeder_id: 0,
      offset_x: 0.0,
      offset_y: 0.0,
      nozzle_up_speed: 100,
      nozzle_down_speed: 80,
    }
  }
}

#[derive(Debug, Clone, Copy, serde::Deserialize, serde::Serialize)]
#[cfg_attr(feature = "wasm", wasm_bindgen::prelude::wasm_bindgen)]
pub struct PickUpFromPosition {
  pub nozzle_id: u8,
  pub x: f32,
  pub y: f32,
  pub nozzle_up_speed: u8,
  pub nozzle_down_speed: u8,
}

#[cfg_attr(feature = "wasm", wasm_bindgen::prelude::wasm_bindgen)]
impl PickUpFromPosition {
  #[cfg_attr(feature = "wasm", wasm_bindgen::prelude::wasm_bindgen(constructor))]
  pub fn new(nozzle_id: u8, x: f32, y: f32) -> Self {
    Self {
      nozzle_id,
      x,
      y,
      ..Default::default()
    }
  }
}

impl Default for PickUpFromPosition {
  fn default() -> Self {
    Self {
      x: 0.0,
      y: 0.0,
      nozzle_id: 0,
      nozzle_up_speed: 100,
      nozzle_down_speed: 80,
    }
  }
}
