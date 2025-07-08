#[macro_export]
macro_rules! impl_into_serialized {
  ($($name: ident),+) => {
    $(
      #[cfg_attr(feature = "wasm", wasm_bindgen::prelude::wasm_bindgen)]
      impl $name {
        #[cfg_attr(feature = "wasm", wasm_bindgen::prelude::wasm_bindgen)]
        pub fn serialize(self) -> Result<Vec<u8>, $crate::JsError> {
          $crate::client_utils::serialize_request(self)
            .map_err(|e: $crate::PnpError| $crate::JsError::new(e.to_string()))
        }
      }
    )+
  };
}

#[macro_export]
macro_rules! impl_from_serialized {
  ($($name: ident),+) => {
    $(
      #[cfg_attr(feature = "wasm", wasm_bindgen::prelude::wasm_bindgen)]
      impl $name {
        pub fn deserialize(bytes: &[u8]) -> Result<Self, $crate::JsError> {
          $crate::client_utils::deserialize_message(bytes)?
            .try_into()
            .map_err(|e: $crate::PnpError| $crate::JsError::new(e.to_string()))
        }
      }
    )+
  };
}
