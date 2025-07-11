use std::collections::HashMap;

use js_sys::Function;
use wasm_bindgen::{JsValue, prelude::wasm_bindgen};

use crate::common::{Component, FeederParams};

#[derive(Default, serde::Deserialize, serde::Serialize)]
pub struct DatabaseData {
  components: HashMap<String, Component>,
  params: HashMap<String, FeederParams>,
}

#[wasm_bindgen]
pub struct Database {
  inner: DatabaseData,
  hook: Option<Function>,
}

#[wasm_bindgen]
impl Database {
  #[wasm_bindgen(constructor)]
  pub fn new() -> Result<Self, String> {
    Ok(Self {
      inner: Default::default(),
      hook: None,
    })
  }

  fn notify_changed(&self) {
    if let Some(hook) = &self.hook {
      let _ = hook.call0(&JsValue::UNDEFINED);
    }
  }

  pub fn set_data(&mut self, data: &[u8]) -> Result<(), String> {
    self.inner = ciborium::from_reader(data).map_err(|e| format!("Deserialize error: {e:?}"))?;
    Ok(())
  }

  pub fn get_data(&self) -> Result<Vec<u8>, String> {
    let mut bytes = Vec::new();
    ciborium::into_writer(&self.inner, &mut bytes)
      .map_err(|e| format!("Serialize error: {e:?}"))?;

    Ok(bytes)
  }

  pub fn on_change(&mut self, callback: Function) {
    self.hook = Some(callback);
  }

  pub fn get_component(&self, id: &str) -> Option<Component> {
    self.inner.components.get(id).cloned()
  }

  pub fn exists_component(&self, id: &str) -> bool {
    self.inner.components.contains_key(id)
  }

  pub fn remove_component(&mut self, id: &str) -> Option<Component> {
    let component = self.inner.components.remove(id);
    if component.is_some() {
      self.notify_changed();
    }
    component
  }

  pub fn get_components(&mut self) -> Vec<Component> {
    self.inner.components.values().cloned().collect()
  }

  pub fn put_component(&mut self, component: &Component) {
    self
      .inner
      .components
      .insert(component.id.clone(), component.clone());

    self.notify_changed();
  }

  pub fn get_param(&self, id: &str) -> Option<FeederParams> {
    self.inner.params.get(id).cloned()
  }

  pub fn put_param(&mut self, params: &FeederParams) {
    self.inner.params.insert(params.id.clone(), params.clone());

    self.notify_changed();
  }
}
