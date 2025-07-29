use std::collections::HashMap;

use kicad_parser_rs::common::{Footprint, FootprintType};
use wasm_bindgen::prelude::wasm_bindgen;

#[wasm_bindgen(getter_with_clone)]
#[derive(Debug, Clone, serde::Deserialize, serde::Serialize)]
pub struct KicadComponent {
  pub footprint_id: String,
  pub name: String,
  pub value: Option<String>,
  pub description: Option<String>,
}

impl TryFrom<Footprint> for KicadComponent {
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

    let name = footprint_id
      .split(":")
      .nth(1)
      .unwrap_or(&footprint_id)
      .to_string();

    Ok(Self {
      name,
      value,

      description: footprint.description,
      footprint_id,
    })
  }
}

#[wasm_bindgen(js_name = "getComponentsFromPcbFile")]
pub fn get_components_from_pcb_file(
  pcb: &super::KicadPcbFile,
) -> Result<Vec<KicadComponent>, String> {
  let mut out: HashMap<String, KicadComponent> = HashMap::new();

  for footprint in pcb.get_pcb().footprints.iter() {
    let Some(attrs) = &footprint.attributes else {
      continue;
    };

    if attrs.footprint_type != FootprintType::Smd {
      continue;
    }

    let component: KicadComponent = footprint.clone().try_into()?;
    out.insert(component.footprint_id.clone(), component);
  }

  Ok(out.into_values().collect())
}
