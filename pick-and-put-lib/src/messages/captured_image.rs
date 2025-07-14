use std::collections::BTreeMap;

use crate::common::PngFile;

#[cfg(feature = "wasm")]
use wasm_bindgen::prelude::*;

#[derive(Debug, Clone, serde::Deserialize, serde::Serialize)]
#[cfg_attr(feature = "wasm", wasm_bindgen(getter_with_clone))]
pub struct CapturedImage {
  pub png: PngFile,
}

impl CapturedImage {
  pub fn new(png: PngFile) -> Self {
    Self { png }
  }
}

#[cfg_attr(feature = "wasm", wasm_bindgen)]
impl CapturedImage {
  #[cfg_attr(feature = "wasm", wasm_bindgen(getter))]
  pub fn public_path(&self) -> String {
    self.png.public_path()
  }
}

#[derive(Default, Debug, Clone, serde::Deserialize, serde::Serialize)]
#[cfg_attr(feature = "wasm", wasm_bindgen(getter_with_clone))]
pub struct CapturedNozzles {
  #[cfg_attr(feature = "wasm", wasm_bindgen(skip))]
  pub nozzles: BTreeMap<u8, PngFile>,
}

impl CapturedNozzles {
  pub fn new(nozzles: BTreeMap<u8, PngFile>) -> Self {
    Self { nozzles }
  }
}

#[cfg_attr(feature = "wasm", wasm_bindgen)]
impl CapturedNozzles {
  #[cfg_attr(feature = "wasm", wasm_bindgen)]
  pub fn get_nozzle(&self, id: u8) -> PngFile {
    self.nozzles.get(&id).expect("Invalid nozzle id").clone()
  }

  #[cfg_attr(feature = "wasm", wasm_bindgen)]
  pub fn all_nozzles(&self) -> Vec<PngFile> {
    self.nozzles.clone().into_values().collect()
  }
}
