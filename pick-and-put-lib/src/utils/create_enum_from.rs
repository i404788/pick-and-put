#[macro_export]
/// A macro to generate an enum that wraps multiple types, along with conversion implementations.
///
/// # Syntax
/// ```ignore
/// create_enum_from! {
///     enum EnumName;
///     Variant1, Variant2, ...
/// }
/// ```
///
/// This macro generates:
/// - An enum named `EnumName` with variants for each provided type, each holding a value of that type.
/// - `From<T>` implementations for each type, allowing conversion into the enum.
/// - `TryInto<T>` implementations for each type, allowing attempted extraction of the inner value, returning a `PnpError` if the variant does not match.
///
/// # Example
/// ```rust
/// # use your_crate::create_enum_from;
/// struct Foo;
/// struct Bar;
///
/// create_enum_from! {
///     enum MyEnum;
///     Foo, Bar
/// }
///
/// let foo = Foo;
/// let my_enum: MyEnum = foo.into();
/// let extracted: Result<Foo, _> = my_enum.try_into();
/// ```
///
/// # Errors
/// The `TryInto<T>` implementation returns a `PnpError::UnexpectedError` if the enum variant does not match the requested type.
///
/// # Derives
/// The generated enum derives `Debug`, `Clone`, `serde::Deserialize`, and `serde::Serialize`.
macro_rules! create_enum_from {
  (enum $enum_name: ident; $($name: ident),+) => {
    #[derive(Debug, Clone, serde::Deserialize, serde::Serialize)]
    #[serde(tag = "type")]
    #[cfg_attr(
      feature = "wasm",
      derive(tsify::Tsify),
      tsify(into_wasm_abi, from_wasm_abi)
    )]
    pub enum $enum_name {
      $(
        $name($name),
      )+
    }


    $(
      impl From<$name> for $enum_name {
        fn from(val: $name) -> Self {
          Self::$name(val)
        }
      }

      impl TryInto<$name> for $enum_name {
        type Error = $crate::PnpError;

        fn try_into(self) -> Result<$name, Self::Error> {
          match self {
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
