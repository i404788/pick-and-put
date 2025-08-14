use wasm_bindgen::prelude::*;

#[derive(Default, Debug, Clone, serde::Deserialize, serde::Serialize)]
#[wasm_bindgen(inspectable)]
pub struct FiducialPoint {
  pub name: Option<String>,
  pub x: f32,
  pub y: f32,
}
