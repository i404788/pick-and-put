#[derive(Debug, Clone, Copy, serde::Deserialize, serde::Serialize)]
#[cfg_attr(feature = "wasm", wasm_bindgen::prelude::wasm_bindgen)]
pub struct ConveyorStatus {
  // pcb_inside: bool,
  pub track_1_active: bool,
  pub track_2_active: bool,
  pub track_3_active: bool,

  pub width_initialized: bool,
  pub width_active: bool,
  pub width_zero: bool,
}
