use std::collections::HashMap;

use js_sys::Function;
use wasm_bindgen::{JsValue, prelude::wasm_bindgen};

use crate::common::{Component, FeederParams};

#[derive(Default, serde::Deserialize, serde::Serialize)]
pub struct DatabaseData {
  components: HashMap<String, Component>,
  params: HashMap<u32, FeederParams>,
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

  #[wasm_bindgen(js_name = "setData")]
  pub fn set_data(&mut self, data: &[u8]) -> Result<(), String> {
    self.inner = ciborium::from_reader(data).map_err(|e| format!("Deserialize error: {e:?}"))?;
    Ok(())
  }

  #[wasm_bindgen(js_name = "getData")]
  pub fn get_data(&self) -> Result<Vec<u8>, String> {
    let mut bytes = Vec::new();
    ciborium::into_writer(&self.inner, &mut bytes)
      .map_err(|e| format!("Serialize error: {e:?}"))?;

    Ok(bytes)
  }

  #[wasm_bindgen(js_name = "onChange")]
  pub fn on_change(&mut self, callback: Function) {
    self.hook = Some(callback);
  }

  #[wasm_bindgen(js_name = "compGet")]
  pub fn comp_get(&self, id: &str) -> Option<Component> {
    self.inner.components.get(id).cloned()
  }

  #[wasm_bindgen(js_name = "compExists")]
  pub fn comp_exists(&self, id: &str) -> bool {
    self.inner.components.contains_key(id)
  }

  #[wasm_bindgen(js_name = "compRemove")]
  pub fn comp_remove(&mut self, id: &str) {
    if self.inner.components.remove(id).is_some() {
      self.notify_changed();
    }
  }

  #[wasm_bindgen(js_name = "compGetAll")]
  pub fn comp_get_all(&mut self) -> Vec<Component> {
    self.inner.components.values().cloned().collect()
  }

  #[wasm_bindgen(js_name = "compPut")]
  pub fn comp_put(&mut self, component: &Component) {
    self
      .inner
      .components
      .insert(component.id.clone(), component.clone());

    self.notify_changed();
  }

  #[wasm_bindgen(js_name = "compSetParamId")]
  pub fn comp_set_param_id(&mut self, component_id: &str, param_id: u32) {
    if let Some(comp) = self.inner.components.get_mut(component_id) {
      comp.feeder_param_id = Some(param_id);
      self.notify_changed();
    }
  }

  #[wasm_bindgen(js_name = "paramGet")]
  pub fn param_get(&self, id: u32) -> Option<FeederParams> {
    self.inner.params.get(&id).cloned()
  }

  #[wasm_bindgen(js_name = "paramGetAll")]
  pub fn param_get_all(&mut self) -> Vec<FeederParams> {
    self.inner.params.values().cloned().collect()
  }

  #[wasm_bindgen(js_name = "paramCreate")]
  pub fn param_new(&mut self) -> FeederParams {
    let id = self.param_next_id();
    let params = FeederParams::new(id);
    self.inner.params.insert(params.id, params.clone());

    self.notify_changed();
    params
  }

  #[wasm_bindgen(js_name = "paramPut")]
  pub fn param_put(&mut self, param: &FeederParams) {
    self.inner.params.insert(param.id, param.clone());
    self.notify_changed();
  }

  #[wasm_bindgen(js_name = "paramRemove")]
  pub fn param_remove(&mut self, id: u32) {
    if self.inner.params.remove(&id).is_some() {
      self.notify_changed();
    };
  }

  #[wasm_bindgen(js_name = "paramExists")]
  pub fn param_exists(&self, id: u32) -> bool {
    self.inner.params.contains_key(&id)
  }

  fn param_next_id(&mut self) -> u32 {
    self.inner.params.keys().max().map_or(1, |id| id + 1)
  }
}
