#[cfg(feature = "wasm")]
use wasm_bindgen::prelude::*;

use crate::common::WebpFile;

#[derive(Debug, Clone, serde::Deserialize, serde::Serialize)]
#[cfg_attr(feature = "wasm", wasm_bindgen(getter_with_clone))]
pub struct NozzleType {
  pub id: String,
  pub name: String,
  pub image: WebpFile,
}

#[cfg_attr(feature = "wasm", wasm_bindgen)]
impl NozzleType {
  #[cfg_attr(feature = "wasm", wasm_bindgen(constructor))]
  pub fn new(id: String, name: String, image: WebpFile) -> Self {
    Self { id, image, name }
  }
}
