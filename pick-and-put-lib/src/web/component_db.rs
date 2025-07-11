use std::collections::HashMap;

use js_sys::Function;
use wasm_bindgen::{JsValue, prelude::wasm_bindgen};

use crate::components::Component;

const STORAGE_KEY: &str = "components";

#[wasm_bindgen]
pub struct ComponentsDatabase {
  inner: HashMap<String, Component>,
  hook: Option<Function>,
}

#[wasm_bindgen]
impl ComponentsDatabase {
  #[wasm_bindgen(constructor)]
  pub fn new() -> Result<Self, String> {
    Ok(Self {
      inner: HashMap::new(),
      hook: None,
    })
  }

  #[wasm_bindgen]
  pub fn from_serialized(&mut self, data: &[u8]) -> Result<(), String> {
    self.inner = ciborium::from_reader(data).map_err(|e| format!("Deserialize error: {e:?}"))?;
    Ok(())
  }

  #[wasm_bindgen]
  pub fn get_serialized(&self) -> Result<Vec<u8>, String> {
    let mut bytes = Vec::new();
    ciborium::into_writer(&self.inner, &mut bytes)
      .map_err(|e| format!("Serialize error: {e:?}"))?;

    Ok(bytes)
  }

  pub fn on_change(&mut self, callback: Function) {
    self.hook = Some(callback);
  }

  #[wasm_bindgen]
  pub fn get(&self, id: &str) -> Option<Component> {
    self.inner.get(id).cloned()
  }

  #[wasm_bindgen]
  pub fn ids(&mut self) -> Vec<String> {
    self.inner.keys().cloned().collect()
  }

  #[wasm_bindgen]
  pub fn set(&mut self, component: &Component) {
    self.inner.insert(component.id.clone(), component.clone());

    if let Some(hook) = &self.hook
      && let Err(e) = hook.call0(&JsValue::UNDEFINED)
    {
      web_sys::console::error_1(&JsValue::from_str(&format!("Error in hook: {e:?}")));
    }
  }
}
