use crate::common::PngFile;

#[derive(Debug, Clone, serde::Deserialize, serde::Serialize)]
#[cfg_attr(
  feature = "wasm",
  wasm_bindgen::prelude::wasm_bindgen(getter_with_clone)
)]
pub struct CapturedImage {
  pub png: PngFile,
  pub nozzle_id: Option<u8>,
}
