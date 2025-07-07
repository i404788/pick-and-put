use crate::impl_from_request;

#[derive(Debug, serde::Deserialize, serde::Serialize)]
#[cfg_attr(feature = "wasm", wasm_bindgen::prelude::wasm_bindgen)]
pub struct ConveyorMove {
  pub track: u8,
  pub board_size: u16,
  pub board_steps: f32,
}

#[derive(Debug, serde::Deserialize, serde::Serialize)]
#[cfg_attr(feature = "wasm", wasm_bindgen::prelude::wasm_bindgen)]
pub struct ConveyorTrackSize {
  pub board_size: f32,
}

#[derive(Debug, serde::Deserialize, serde::Serialize)]
#[cfg_attr(feature = "wasm", wasm_bindgen::prelude::wasm_bindgen)]
pub enum Conveyor {
  Raise,
  Lower,
  Block,
  Unblock,
  TrackZero,
}

impl_from_request!(ConveyorMove, ConveyorTrackSize, Conveyor);
