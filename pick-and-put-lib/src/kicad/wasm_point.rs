use wasm_bindgen::prelude::*;

#[derive(Default, Debug, Clone, PartialEq, serde::Deserialize, serde::Serialize)]
#[wasm_bindgen(getter_with_clone, inspectable)]
pub struct FiducialPoint {
  pub name: Option<String>,
  pub x: f32,
  pub y: f32,
  pub inverted: bool,
}
