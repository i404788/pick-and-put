#[derive(Debug, Default, Clone, Copy, serde::Deserialize, serde::Serialize)]
#[cfg_attr(feature = "wasm", wasm_bindgen::prelude::wasm_bindgen)]
pub struct HeadGetPosition {
  pub initialize: bool,
}

#[cfg_attr(feature = "wasm", wasm_bindgen::prelude::wasm_bindgen)]
impl HeadGetPosition {
  #[cfg_attr(feature = "wasm", wasm_bindgen::prelude::wasm_bindgen(constructor))]
  pub fn new() -> Self {
    Self { initialize: false }
  }

  pub fn and_initialize() -> Self {
    Self { initialize: true }
  }
}
