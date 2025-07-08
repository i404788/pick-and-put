use crate::PnpError;

#[derive(Debug, Clone, serde::Deserialize, serde::Serialize)]
#[cfg_attr(
  feature = "wasm",
  wasm_bindgen::prelude::wasm_bindgen(getter_with_clone)
)]
pub struct JsError {
  pub message: String,
}

impl JsError {
  pub fn new(message: String) -> Self {
    JsError { message }
  }
}

impl From<PnpError> for JsError {
  fn from(err: PnpError) -> Self {
    JsError::new(err.to_string())
  }
}
