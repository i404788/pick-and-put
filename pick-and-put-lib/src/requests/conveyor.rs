#[derive(Debug, Clone, Copy, serde::Deserialize, serde::Serialize)]
#[cfg_attr(feature = "wasm", wasm_bindgen::prelude::wasm_bindgen)]
pub struct ConveyorMove {
  pub track: u8,
  pub board_size: u16,
  pub board_steps: f32,
  pub speed: f32,
  pub acceleration: f32,
}

#[derive(Debug, Clone, Copy, serde::Deserialize, serde::Serialize)]
#[cfg_attr(feature = "wasm", wasm_bindgen::prelude::wasm_bindgen)]
pub struct ConveyorSetTrackSize {
  pub track_size: f32,
}

#[derive(Debug, Clone, Copy, serde::Deserialize, serde::Serialize)]
#[cfg_attr(feature = "wasm", wasm_bindgen::prelude::wasm_bindgen)]
pub enum ConveyorActionType {
  Raise,
  Lower,
  Block,
  Unblock,
  TrackZero,
}

#[derive(Debug, Clone, Copy, serde::Deserialize, serde::Serialize)]
#[cfg_attr(feature = "wasm", wasm_bindgen::prelude::wasm_bindgen)]
pub struct ConveyorAction {
  pub action: ConveyorActionType,
}
