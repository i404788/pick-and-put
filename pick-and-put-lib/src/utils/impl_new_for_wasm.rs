#[macro_export]
macro_rules! impl_new_for_wasm {
  ($name: ident::default()) => {
    #[cfg_attr(feature = "wasm", wasm_bindgen::prelude::wasm_bindgen)]
    impl $name {
      #[cfg_attr(feature = "wasm", wasm_bindgen::prelude::wasm_bindgen(constructor))]
      pub fn new() -> Self {
        Self::default()
      }
    }
  };

  ($name: ident {}) => {
    #[cfg_attr(feature = "wasm", wasm_bindgen::prelude::wasm_bindgen)]
    impl $name {
      #[cfg_attr(feature = "wasm", wasm_bindgen::prelude::wasm_bindgen(constructor))]
      pub fn new() -> Self {
        Self {}
      }
    }
  };
  ($name: ident $values: block ) => {
    #[cfg_attr(feature = "wasm", wasm_bindgen::prelude::wasm_bindgen)]
    impl $name {
      #[cfg_attr(feature = "wasm", wasm_bindgen::prelude::wasm_bindgen(constructor))]
      pub fn new() -> Self {
        $values
      }
    }
  };
}
