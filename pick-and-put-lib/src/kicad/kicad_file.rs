use std::collections::HashMap;

use kicad_parser_rs::{common::GetBoundingBox, pcb_file::PcbFile};
use wasm_bindgen::prelude::*;

use crate::kicad::pcb_file_components::KicadFileComponent;

#[derive(Default, Debug, Clone, serde::Deserialize, serde::Serialize)]
#[wasm_bindgen(getter_with_clone, inspectable)]
pub struct KicadPcbFile {
  pub name: String,

  #[serde(skip)]
  pcb_file: PcbFile,
}

#[wasm_bindgen]
impl KicadPcbFile {
  #[wasm_bindgen(constructor)]
  pub fn new(name: String, bytes: &[u8]) -> Result<Self, String> {
    let content = String::from_utf8_lossy(bytes);

    let pcb_file = kicad_parser_rs::pcb_file::parse_pcb_file(&content)
      .map_err(|e| format!("Failed to parse PCB file: {e:?}"))?;

    Ok(Self { name, pcb_file })
  }

  #[wasm_bindgen(js_name = "boardWidth", getter)]
  pub fn board_width(&self) -> f32 {
    let bounding = self.pcb_file.bounding_box();
    bounding.width() as f32
  }

  #[wasm_bindgen(js_name = "boardHeight", getter)]
  pub fn board_height(&self) -> f32 {
    let bounding = self.pcb_file.bounding_box();
    bounding.height() as f32
  }

  #[wasm_bindgen(js_name = "getComponents")]
  pub fn get_components(&self) -> Result<Vec<KicadFileComponent>, String> {
    use kicad_parser_rs::common::FootprintType;
    let mut out: Vec<KicadFileComponent> = Vec::new();

    for footprint in self.pcb_file.footprints.iter() {
      let Some(attrs) = &footprint.attributes else {
        continue;
      };

      if attrs.footprint_type != FootprintType::Smd {
        continue;
      }

      let component: KicadFileComponent = footprint.clone().try_into()?;
      out.push(component);
    }

    Ok(out)
  }
}

impl KicadPcbFile {
  pub fn get_pcb(&self) -> &PcbFile {
    &self.pcb_file
  }
}
