use kicad_parser_rs::common::Footprint;
#[cfg(feature = "wasm")]
use wasm_bindgen::prelude::*;

#[derive(Default, Debug, Clone, serde::Deserialize, serde::Serialize)]
#[cfg_attr(feature = "wasm", wasm_bindgen(getter_with_clone))]
pub struct Component {
  pub id: String,
  pub name: String,
  pub description: Option<String>,
  pub value: Option<String>,

  pub feeder_param_id: Option<String>,
  pub kicad_footprint: Option<String>,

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

impl TryFrom<Footprint> for Component {
  type Error = String;

  fn try_from(footprint: Footprint) -> Result<Self, Self::Error> {
    let footprint_id = footprint
      .library_link
      .clone()
      .ok_or("Footprint `library_link` is missing")?;

    let value = footprint
      .properties
      .get("Value")
      .or_else(|| footprint.properties.get("value"))
      .cloned();

    let id = if let Some(value) = &value {
      format!("{footprint_id}__{value}")
    } else {
      footprint_id.clone()
    };

    let name = footprint_id
      .split(":")
      .nth(1)
      .unwrap_or(&footprint_id)
      .to_string();

    Ok(Self {
      id,
      name,
      value,

      description: footprint.description,

      kicad_footprint: Some(footprint_id),
      ..Default::default()
    })
  }
}
