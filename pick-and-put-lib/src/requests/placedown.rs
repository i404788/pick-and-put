#[derive(Debug, Clone, Copy, serde::Deserialize, serde::Serialize)]
#[cfg_attr(feature = "wasm", wasm_bindgen::prelude::wasm_bindgen)]
pub struct PlaceDownAtPosition {
  pub nozzle_id: u8,
  pub x: u16,
  pub y: u16,
}
