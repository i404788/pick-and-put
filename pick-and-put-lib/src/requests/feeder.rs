#[derive(Debug, Clone, Copy, serde::Deserialize, serde::Serialize)]
#[cfg_attr(feature = "wasm", wasm_bindgen::prelude::wasm_bindgen)]
pub enum FeederActionType {
  Open,
  Close,
}

#[derive(Debug, Clone, Copy, serde::Deserialize, serde::Serialize)]
#[cfg_attr(feature = "wasm", wasm_bindgen::prelude::wasm_bindgen)]
pub struct FeederAction {
  pub id: u32,
  pub action: FeederActionType,
}

#[cfg_attr(feature = "wasm", wasm_bindgen::prelude::wasm_bindgen)]
impl FeederAction {
  pub fn open(id: u32) -> Self {
    FeederAction {
      id,
      action: FeederActionType::Open,
    }
  }

  pub fn close(id: u32) -> Self {
    FeederAction {
      id,
      action: FeederActionType::Close,
    }
  }

  pub fn get_id(&self) -> u32 {
    self.id
  }
}
