#[derive(Debug, Clone, serde::Deserialize, serde::Serialize)]
#[cfg_attr(
  feature = "wasm",
  wasm_bindgen::prelude::wasm_bindgen(getter_with_clone)
)]
pub struct CapturedImage {
  pub width: u32,
  pub height: u32,
  pub png: Vec<u8>,
  pub nozzle_id: Option<u8>,
}
