use kicad_parser_rs::common::{FootprintType, GetBoundingBox};
#[cfg(feature = "wasm")]
use wasm_bindgen::prelude::*;

#[derive(Default, Debug, Clone, serde::Deserialize, serde::Serialize)]
#[cfg_attr(feature = "wasm", wasm_bindgen(getter_with_clone))]
pub struct Program {
  pub kicad_name: String,
  pub pcb_width: f64,
  pub pcb_height: f64,
  pub fiducials: Vec<ExpectedFiducial>,
  pub steps: Vec<crate::requests::Request>,
}

#[derive(Default, Debug, Clone, serde::Deserialize, serde::Serialize)]
#[cfg_attr(feature = "wasm", wasm_bindgen)]
pub struct ExpectedFiducial {
  pub x: f64,
  pub y: f64,
}

// #[cfg_attr(feature = "wasm", wasm_bindgen)]
// impl Program {
//   #[cfg_attr(feature = "wasm", wasm_bindgen)]
//   pub fn from_kicad(pcb_file: String) -> Result<Self, String> {
//     let content = kicad_parser_rs::pcb_file::parse_pcb_file(&pcb_file)
//       .map_err(|e| format!("Failed to parse PCB file: {:?}", e))?;

//     let mut steps = Vec::new();

//     for footprint in content.footprints.iter() {
//       let Some(attrs) = footprint.attributes else {
//         continue;
//       };

//       if attrs.do_not_populate || attrs.footprint_type != FootprintType::Smd {
//         continue;
//       }

//       let bounding = footprint.bounding_box();
//     }

//     // Extract board dimensions
//     if let Some(outline) = content.extra() {
//       println!(
//         "Board size: {:.1} × {:.1} mm",
//         outline.width_mm, outline.height_mm
//       );
//     } else {
//       println!("No board outline found.");
//     }

//     // Create a new Program instance
//     *self = Program {
//       kicad_name: pcb_file,
//       pcb_width: content.width_mm,
//       pcb_height: content.height_mm,
//       steps,
//     };
//   }
// }
