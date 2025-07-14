#[cfg(feature = "wasm")]
use wasm_bindgen::prelude::*;

#[derive(Default, Debug, Clone, serde::Deserialize, serde::Serialize)]
#[cfg_attr(feature = "wasm", wasm_bindgen(getter_with_clone))]
pub struct Component {
  pub id: String,
  pub name: String,
  pub description: Option<String>,
  pub value: Option<String>,

  pub feeder_param_id: Option<u32>,
  pub kicad_footprint: Option<String>,

  /// Tested nozzle types for this component.
  /// If none are specified, the component is compatible with all nozzle types.
  pub nozzle_type_ids: Option<Vec<String>>,

  /// This is the ID of the feeder that this component is expected to be in.
  /// Only if the component was in the feeder last time it was used.
  pub expected_in_feeder_id: Option<u32>,
}

#[cfg_attr(feature = "wasm", wasm_bindgen)]
impl Component {
  #[cfg_attr(feature = "wasm", wasm_bindgen(constructor))]
  pub fn new(id: String, name: String) -> Self {
    Self {
      id,
      name,
      ..Default::default()
    }
  }
}
