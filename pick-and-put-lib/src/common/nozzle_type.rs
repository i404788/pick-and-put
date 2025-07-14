#[cfg(feature = "wasm")]
use wasm_bindgen::prelude::*;

use crate::common::PngFile;

#[derive(Default, Debug, Clone, serde::Deserialize, serde::Serialize)]
#[cfg_attr(feature = "wasm", wasm_bindgen(getter_with_clone))]
pub struct NozzleType {
  pub id: String,
  pub name: String,
  pub image: PngFile,
}
