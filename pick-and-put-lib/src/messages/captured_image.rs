use std::collections::BTreeMap;

use crate::common::PngFile;

#[cfg(feature = "wasm")]
use wasm_bindgen::prelude::*;

#[derive(Debug, Clone, serde::Deserialize, serde::Serialize)]
#[cfg_attr(feature = "wasm", wasm_bindgen(getter_with_clone))]
pub struct CapturedImage(pub PngFile);

impl CapturedImage {
  pub fn new(png: PngFile) -> Self {
    Self(png)
  }
}

#[derive(Default, Debug, Clone, serde::Deserialize, serde::Serialize)]
#[cfg_attr(feature = "wasm", wasm_bindgen(getter_with_clone))]
pub struct CapturedNozzles(BTreeMap<u8, CapturedImage>);

impl CapturedNozzles {
  pub fn new(map: BTreeMap<u8, CapturedImage>) -> Self {
    Self(map)
  }
}

#[cfg_attr(feature = "wasm", wasm_bindgen)]
impl CapturedNozzles {
  #[cfg_attr(feature = "wasm", wasm_bindgen)]
  pub fn get_nozzle(&self, id: u8) -> CapturedImage {
    self.0.get(&id).expect("Invalid nozzle id").clone()
  }
}
