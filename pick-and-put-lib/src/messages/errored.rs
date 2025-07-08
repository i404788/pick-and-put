use crate::PnpError;

#[derive(Debug, Clone, serde::Deserialize, serde::Serialize)]
#[cfg_attr(
  feature = "wasm",
  wasm_bindgen::prelude::wasm_bindgen(getter_with_clone)
)]
pub struct Errored {
  pub message: String,
}

impl Errored {
  pub fn new(message: String) -> Self {
    Self { message }
  }
}

impl From<PnpError> for Errored {
  fn from(err: PnpError) -> Self {
    Self {
      message: err.to_string(),
    }
  }
}
