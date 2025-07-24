use std::collections::BTreeMap;

use crate::common::WebpFile;

#[cfg(feature = "wasm")]
use wasm_bindgen::prelude::*;

#[derive(Debug, Clone, serde::Deserialize, serde::Serialize)]
#[cfg_attr(feature = "wasm", wasm_bindgen(getter_with_clone))]
pub struct CapturedImage {
  pub png: WebpFile,
}

impl CapturedImage {
  pub fn new(png: WebpFile) -> Self {
    Self { png }
  }
}

#[derive(Default, Debug, Clone, serde::Deserialize, serde::Serialize)]
#[cfg_attr(feature = "wasm", wasm_bindgen(getter_with_clone))]
pub struct CapturedNozzles {
  #[cfg_attr(feature = "wasm", wasm_bindgen(skip))]
  pub nozzles: BTreeMap<u8, WebpFile>,
}

impl CapturedNozzles {
  pub fn new(nozzles: BTreeMap<u8, WebpFile>) -> Self {
    Self { nozzles }
  }
}

#[cfg_attr(feature = "wasm", wasm_bindgen)]
impl CapturedNozzles {
  #[cfg_attr(feature = "wasm", wasm_bindgen)]
  pub fn get_nozzle(&self, id: u8) -> WebpFile {
    self.nozzles.get(&id).expect("Invalid nozzle id").clone()
  }

  #[cfg_attr(feature = "wasm", wasm_bindgen)]
  pub fn all_nozzles(&self) -> Vec<WebpFile> {
    self.nozzles.clone().into_values().collect()
  }
}
