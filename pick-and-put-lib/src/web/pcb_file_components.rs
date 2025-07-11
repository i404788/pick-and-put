use std::collections::HashMap;

use kicad_parser_rs::common::{Footprint, FootprintType};
use wasm_bindgen::prelude::wasm_bindgen;

use crate::common::Component;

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

#[wasm_bindgen(js_name = "getComponentsFromPcbFile")]
pub fn get_components_from_pcb_file(pcb: &super::KicadPcbFile) -> Result<Vec<Component>, String> {
  let mut out: HashMap<String, Component> = HashMap::new();

  for footprint in pcb.get_pcb().footprints.iter() {
    let Some(attrs) = &footprint.attributes else {
      continue;
    };

    if attrs.footprint_type != FootprintType::Smd {
      continue;
    }

    let component: Component = footprint.clone().try_into()?;
    out.insert(component.id.clone(), component);
  }

  Ok(out.into_values().collect())
}
