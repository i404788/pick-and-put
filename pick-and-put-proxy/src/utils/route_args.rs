#[macro_export]
macro_rules! from_route_args {
  (impl From<$name: ident> for $target: ty; $($field:ident),*; Option<$($optional:ident),*>) => {

    impl From<$name> for $target {
      fn from(args: $name) -> Self {
        let mut value = Self {
          $(
            $field: args.$field,
          )*
          ..Default::default()
        };

        $(
          if let Some($optional) = args.$optional {
            value.$optional = $optional;
          }
        )*

        value
      }
    }
  };
}
