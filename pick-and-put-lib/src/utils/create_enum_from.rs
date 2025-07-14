// const F = std::concat_idents!();

#[macro_export]
macro_rules! create_enum_from {
  (
    struct $struct_name: ident;
    enum $enum_name: ident;
    $($name: ident),+
  ) => {
    #[derive(Debug, Clone, serde::Deserialize, serde::Serialize)]
    pub enum $enum_name {
      $(
        $name($name),
      )+
    }

    #[derive(Debug, Clone, serde::Deserialize, serde::Serialize)]
    #[cfg_attr(feature = "wasm", wasm_bindgen(inspectable))]
    pub struct $struct_name {
      tag: Option<u32>,
      #[cfg_attr(feature = "wasm", wasm_bindgen(skip))]
      inner: $enum_name
    }

    impl $struct_name {
      pub fn with_tag(mut self, tag: u32) -> Self {
        self.set_tag(tag);
        self
      }

      pub fn same_tag(mut self, tag: Option<u32>) -> Self {
        self.tag = tag;
        self
      }

      pub fn set_tag(&mut self, tag: u32) {
        self.tag = Some(tag)
      }

      pub fn inner(&self) -> &$enum_name {
        &self.inner
      }

      pub fn into_inner(self) -> $enum_name {
        self.inner
      }

      fn inner_name(&self) -> &'static str {
        match self.inner {
          $(
            $enum_name::$name(..) => stringify!($name),
          )+
        }
      }
    }

    paste::paste! {
      #[cfg_attr(feature = "wasm", wasm_bindgen)]
      impl $struct_name {
        #[cfg_attr(feature = "wasm", wasm_bindgen(getter, js_name = "type", unchecked_return_type = ""$( "'" $name "'" )"|"+""))]
        pub fn get_type_js(&self) -> String {
          self.inner_name().to_string()
        }

        #[cfg_attr(feature = "wasm", wasm_bindgen(getter))]
        pub fn tag(&self) -> Option<u32> {
          self.tag
        }
      }
    }


    $(
      #[cfg(feature = "wasm")]
      paste::paste!{
        #[wasm_bindgen]
        impl $struct_name {
          #[wasm_bindgen(js_name = "is" $name "")]
          pub fn [<is_ $name:snake _js>](&self) -> bool {
            matches!(self.inner, $enum_name::$name(..))
          }

          #[wasm_bindgen(js_name = "into" $name "")]
          pub fn [<try_into_ $name:snake _js>](self) -> Result<$name, String> {
            TryInto::<$name>::try_into(self).map_err(|e| e.to_string())
          }
        }
      }

      impl From<$name> for $struct_name {
        fn from(val: $name) -> Self {
          Self { tag: None, inner: $enum_name::$name(val) }
        }
      }

      impl TryInto<$name> for $struct_name {
        type Error = $crate::PnpError;

        fn try_into(self) -> Result<$name, Self::Error> {
          match self.inner {
            $enum_name::$name(inner) => Ok(inner),
            _ => Err($crate::PnpError::UnexpectedError(format!(
              "Expected {}, found {:?}",
              stringify!($name),
              self
            ))),
          }
        }
      }
    )+
  };
}
