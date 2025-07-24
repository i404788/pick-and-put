use std::collections::HashMap;

use js_sys::Function;
use wasm_bindgen::{JsValue, prelude::wasm_bindgen};

use crate::common::{Component, FeederParams, NozzleType};

#[derive(Default, serde::Deserialize, serde::Serialize)]
pub struct DatabaseData {
  components: HashMap<String, Component>,
  nozzles: HashMap<String, NozzleType>,
  params: HashMap<u32, FeederParams>,
}

#[wasm_bindgen]
pub struct Database {
  data: DatabaseData,
  hook: Option<Function>,
}

#[wasm_bindgen]
impl Database {
  #[wasm_bindgen(constructor)]
  pub fn new() -> Result<Self, String> {
    Ok(Self {
      data: Default::default(),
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
    self.data = ciborium::from_reader(data).map_err(|e| format!("Deserialize error: {e:?}"))?;
    Ok(())
  }

  #[wasm_bindgen(js_name = "getData")]
  pub fn get_data(&self) -> Result<Vec<u8>, String> {
    let mut bytes = Vec::new();
    ciborium::into_writer(&self.data, &mut bytes).map_err(|e| format!("Serialize error: {e:?}"))?;

    Ok(bytes)
  }

  #[wasm_bindgen(js_name = "onChange")]
  pub fn on_change(&mut self, callback: Function) {
    self.hook = Some(callback);
  }
}

macro_rules! impl_database {
  ($inner_key: ident: $name: ident, u32, next_id) => {
    paste::paste! {
      #[cfg(feature = "wasm")]
      #[wasm_bindgen]
      impl Database {
        #[wasm_bindgen(js_name = "" $name:camel "NextId")]
        pub fn [<$name:snake _next_id>](&self) -> u32 {
          self.data.params.keys().max().map_or(1, |id| id + 1)
        }
      }
    }
    impl_database!($inner_key: $name, u32);
  };

  ($inner_key: ident: $name: ident, $key: ty) => {
    paste::paste! {
      #[cfg(feature = "wasm")]
      #[wasm_bindgen]
      impl Database {
        #[wasm_bindgen(js_name = "" $name:camel "FindOneMaybe")]
        pub fn [<$name:snake _find_one_maybe>](&self, key: $key) -> Option<$name> {
          self.data.$inner_key.get(&key).cloned()
        }

        #[wasm_bindgen(js_name = "" $name:camel "FindOne")]
        pub fn [<$name:snake _find_one>](&self, key: $key) -> Result<$name, String> {
          self.data.$inner_key.get(&key).cloned().ok_or_else(|| format!("{} with key {key} not found", stringify!($name)))
        }

        #[wasm_bindgen(js_name = "" $name:camel "Exists")]
        pub fn [<$name:snake _exists>](&self, key: $key) -> bool {
          self.data.$inner_key.get(&key).is_some()
        }

        #[wasm_bindgen(js_name = "" $name:camel "Remove")]
        pub fn [<$name:snake _remove>](&mut self, key: $key) {
          if self.data.$inner_key.remove(&key).is_some() {
            self.notify_changed();
          }
        }

        #[wasm_bindgen(js_name = "" $name:camel "FindAll")]
        pub fn [<$name:snake _find_all>](&mut self) -> Vec<$name> {
          self.data.$inner_key.values().cloned().collect()
        }

        #[wasm_bindgen(js_name = "" $name:camel "Put")]
        pub fn [<$name:snake _put>](&mut self, val: &$name) {
          self.data.$inner_key.insert(val.id.clone(), val.clone());
          self.notify_changed();
        }
      }
    }
  };
}

#[cfg(feature = "wasm")]
impl_database!(components: Component, String);

#[cfg(feature = "wasm")]
impl_database!(nozzles: NozzleType, String);

#[cfg(feature = "wasm")]
impl_database!(params: FeederParams, u32, next_id);
