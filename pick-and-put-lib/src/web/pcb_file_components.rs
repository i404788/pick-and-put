use std::{collections::HashMap, hash::Hash};

use kicad_parser_rs::common::FootprintType;
use wasm_bindgen::prelude::wasm_bindgen;

use crate::common::{Component, KicadPcbFile};

#[wasm_bindgen(js_name = "getComponentsFromPcbFile")]
pub fn get_components_from_pcb_file(pcb: &KicadPcbFile) -> Result<Vec<Component>, String> {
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
