/// Macro to implement `From<T>` for `super::Request` for one or more types.
///
/// For each provided type, this macro generates an implementation of the `From` trait,
/// allowing conversion from the type into a `super::Request` by wrapping the value
/// in the corresponding enum variant.
///
/// # Example
/// ```ignore
/// impl_from_request!(Foo, Bar);
/// // Expands to:
/// // impl From<Foo> for super::Request { ... }
/// // impl From<Bar> for super::Request { ... }
/// ```
#[macro_export]
macro_rules! impl_from_request {
  ($($name: ident),+) => {$(
    impl From<$name> for super::Request {
      fn from(val: $name) -> Self {
        Self::$name(val)
      }
    }
  )+
};
}
