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
pub struct NozzleStatus(BTreeMap<u8, NozzlePos>);

impl NozzleStatus {
  pub fn new(map: BTreeMap<u8, NozzlePos>) -> Self {
    Self(map)
  }
}

#[cfg_attr(feature = "wasm", wasm_bindgen)]
impl NozzleStatus {
  #[cfg_attr(feature = "wasm", wasm_bindgen)]
  pub fn get_nozzle(&self, id: u8) -> NozzlePos {
    self.0.get(&id).expect("Invalid nozzle id").clone()
  }
}
