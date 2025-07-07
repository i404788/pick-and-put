#[derive(Debug, Clone, Copy, serde::Deserialize, serde::Serialize)]
#[cfg_attr(feature = "wasm", wasm_bindgen::prelude::wasm_bindgen)]
pub struct ConveyorMove {
  pub track: u8,
  pub board_size: u16,
  pub board_steps: f32,
}

#[derive(Debug, Clone, Copy, serde::Deserialize, serde::Serialize)]
#[cfg_attr(feature = "wasm", wasm_bindgen::prelude::wasm_bindgen)]
pub struct ConveyorSetTrackSize {
  pub track_size: f32,
}

#[derive(Debug, Clone, Copy, serde::Deserialize, serde::Serialize)]
#[cfg_attr(feature = "wasm", wasm_bindgen::prelude::wasm_bindgen)]
pub enum ConveyorAction {
  Raise,
  Lower,
  Block,
  Unblock,
  TrackZero,
}
