#[cfg(feature = "wasm")]
use wasm_bindgen::prelude::*;

#[derive(Default, Debug, Clone, serde::Deserialize, serde::Serialize)]
#[cfg_attr(feature = "wasm", wasm_bindgen(getter_with_clone))]
pub struct FeederParams {
  pub id: String,

  // TODO: What is z-size?
  pub z_size: Option<f64>,

  pub allowed_nozzles: Option<Vec<String>>,
  pub pickup_rotation: Option<f64>,

  pub offset_x: Option<f64>,
  pub offset_y: Option<f64>,
  pub offset_z: Option<f64>,

  pub width: Option<f64>,
  pub height: Option<f64>,
}

#[cfg_attr(feature = "wasm", wasm_bindgen)]
impl FeederParams {
  #[cfg_attr(feature = "wasm", wasm_bindgen(constructor))]
  pub fn new(id: String) -> Self {
    Self {
      id,
      ..Default::default()
    }
  }

  pub fn set_offset(&mut self, x: f64, y: f64, z: f64) {
    self.offset_x = Some(x);
    self.offset_y = Some(y);
    self.offset_z = Some(z);
  }

  pub fn set_size(&mut self, width: f64, height: f64) {
    self.width = Some(width);
    self.height = Some(height);
  }
}
