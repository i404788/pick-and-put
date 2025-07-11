#[cfg(feature = "wasm")]
use wasm_bindgen::prelude::*;

#[derive(Default, Debug, Clone, serde::Deserialize, serde::Serialize)]
#[cfg_attr(feature = "wasm", wasm_bindgen(getter_with_clone))]
pub struct Component {
  pub id: String,
  pub name: String,
  pub feeder: FeederParams,
  pub identifiers: KicadIdentifiers,

  /// This is the ID of the feeder that this component is expected to be in.
  /// Only if the component was in the feeder last time it was used.
  pub expected_in_feeder_id: Option<u32>,
}

#[cfg_attr(feature = "wasm", wasm_bindgen)]
impl Component {
  #[cfg_attr(feature = "wasm", wasm_bindgen)]
  pub fn new(id: String, name: String) -> Self {
    Self {
      id,
      name,
      ..Default::default()
    }
  }

  #[cfg_attr(feature = "wasm", wasm_bindgen)]
  pub fn set_feeder_params(&mut self, params: FeederParams) {
    self.feeder = params;
  }

  #[cfg_attr(feature = "wasm", wasm_bindgen)]
  pub fn set_identifiers(&mut self, identifiers: KicadIdentifiers) {
    self.identifiers = identifiers;
  }
}

#[derive(Default, Debug, Clone, serde::Deserialize, serde::Serialize)]
#[cfg_attr(
  feature = "wasm",
  derive(tsify::Tsify),
  tsify(into_wasm_abi, from_wasm_abi)
)]
pub struct FeederParams {
  pub z_size: Option<f64>,
  pub nozzles: Option<Vec<String>>,
  pub rotation: Option<f64>,
  pub xyz_offset: Option<(f64, f64, f64)>,
  pub size: Option<(f64, f64)>,
}

#[derive(Default, Debug, Clone, serde::Deserialize, serde::Serialize)]
#[cfg_attr(
  feature = "wasm",
  derive(tsify::Tsify),
  tsify(into_wasm_abi, from_wasm_abi)
)]
pub struct KicadIdentifiers {
  pub footprint_id: Option<String>,
  pub value: Option<String>,
}
