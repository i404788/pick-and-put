use kicad_parser_rs::pcb_file::PcbFile;
use wasm_bindgen::prelude::*;

#[derive(Default, Debug, Clone, serde::Deserialize, serde::Serialize)]
#[wasm_bindgen(getter_with_clone)]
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
}

impl KicadPcbFile {
  pub fn get_pcb(&self) -> &PcbFile {
    &self.pcb_file
  }
}
