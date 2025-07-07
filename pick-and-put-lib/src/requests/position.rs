#[derive(Debug, Clone, Copy, serde::Deserialize, serde::Serialize)]
#[cfg_attr(feature = "wasm", wasm_bindgen::prelude::wasm_bindgen)]
pub enum HeadGetPosition {
  Retreive,
  Initialize,
}

impl HeadGetPosition {
  pub fn get_position() -> Self {
    Self::Retreive
  }

  pub fn initialize() -> Self {
    Self::Initialize
  }
}
