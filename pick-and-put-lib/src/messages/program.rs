use crate::requests::Request;

#[derive(Default, Debug, Clone, serde::Deserialize, serde::Serialize)]
#[cfg_attr(
  feature = "wasm",
  wasm_bindgen::prelude::wasm_bindgen(getter_with_clone)
)]
pub struct ActiveProgramSteps {
  pub steps: Vec<Request>,
}

#[derive(Default, Debug, Clone, serde::Deserialize, serde::Serialize)]
#[cfg_attr(feature = "wasm", wasm_bindgen::prelude::wasm_bindgen)]
pub struct ActiveProgramStatus {
  // Wether any program is currently set
  pub set: bool,
  pub is_paused: bool,
  pub current_step: usize,
  pub total_steps: usize,
}

#[derive(Default, Debug, Clone, serde::Deserialize, serde::Serialize)]
#[cfg_attr(
  feature = "wasm",
  wasm_bindgen::prelude::wasm_bindgen(getter_with_clone)
)]
pub struct ActiveProgramErrored {
  // Wether any program is currently set
  pub message: String,
  pub png: Option<Vec<u8>>,

  pub step: usize,
  pub total_steps: usize,
}
