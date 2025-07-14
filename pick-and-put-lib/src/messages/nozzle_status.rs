use std::collections::BTreeMap;

#[cfg(feature = "wasm")]
use wasm_bindgen::prelude::*;

#[derive(Debug, Clone, serde::Deserialize, serde::Serialize)]
#[cfg_attr(feature = "wasm", wasm_bindgen)]
pub struct NozzlePos {
  pub target: i16,
  pub actual: i16,
}

#[derive(Debug, Clone, serde::Deserialize, serde::Serialize)]
#[cfg_attr(feature = "wasm", wasm_bindgen)]
pub struct NozzleStatus {
  nozzles: BTreeMap<u8, NozzlePos>,
}

impl NozzleStatus {
  pub fn new(nozzles: BTreeMap<u8, NozzlePos>) -> Self {
    Self { nozzles }
  }
}

#[cfg_attr(feature = "wasm", wasm_bindgen)]
impl NozzleStatus {
  #[cfg_attr(feature = "wasm", wasm_bindgen)]
  pub fn get_nozzle(&self, id: u8) -> NozzlePos {
    self.nozzles.get(&id).expect("Invalid nozzle id").clone()
  }

  #[cfg_attr(feature = "wasm", wasm_bindgen)]
  pub fn all_nozzles(&self) -> Vec<NozzlePos> {
    self.nozzles.clone().into_values().collect()
  }
}
