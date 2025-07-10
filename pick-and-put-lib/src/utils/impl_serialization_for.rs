#[macro_export]
macro_rules! impl_serialize {
  ($($name: ident),+) => {
    $(
      #[cfg_attr(feature = "wasm", wasm_bindgen::prelude::wasm_bindgen)]
      impl $name {
        #[cfg_attr(feature = "wasm", wasm_bindgen::prelude::wasm_bindgen)]
        pub fn serialize(self) -> Result<Vec<u8>, $crate::JsError> {
          $crate::utils::serialize_request(self)
            .map_err(|e: $crate::PnpError| $crate::JsError::new(e.to_string()))
        }

        #[cfg_attr(feature = "wasm", wasm_bindgen::prelude::wasm_bindgen)]
        #[wasm_bindgen::prelude::wasm_bindgen(js_name = serializeTagged)]
        pub fn serialize_tagged(self, tag: u32) -> Result<Vec<u8>, $crate::JsError> {
          $crate::utils::serialize_request_tagged(self, tag)
            .map_err(|e: $crate::PnpError| $crate::JsError::new(e.to_string()))
        }
      }
    )+
  };
}
