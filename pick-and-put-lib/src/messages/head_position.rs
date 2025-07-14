use std::fmt::Display;

#[derive(Debug, Clone, Copy, serde::Deserialize, serde::Serialize)]
#[cfg_attr(feature = "wasm", wasm_bindgen::prelude::wasm_bindgen)]
pub struct HeadPosition {
  pub current_x: f32,
  pub target_x: f32,
  pub current_y: f32,
  pub target_y: f32,
}

impl Display for HeadPosition {
  fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
    f.debug_struct("Pos")
      .field("x", &self.current_x)
      .field("y", &self.current_y)
      .finish()
  }
}
