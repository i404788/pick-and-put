#[macro_export]
macro_rules! make_db_routes {
  ($ident: ident $(, $other: ident)*) => {
    ::pastey::paste! {
      use $crate::database::DatabaseEntryDb;

      trait __AssertImpl: $crate::database::DatabaseEntry {}
      impl __AssertImpl for $ident {}

      #[qubit_macros::handler(query)]
      fn get(_ctx: $crate::RouteCtx, uuid: uuid::Uuid) -> $crate::Result<$ident> {
        $ident::db_get(&uuid)
      }

      #[qubit_macros::handler(query)]
      async fn ids(_ctx: $crate::RouteCtx, ) -> $crate::Result<Vec<uuid::Uuid>> {
        $ident::db_list_ids()
      }

      #[qubit_macros::handler(mutation)]
      async fn remove(_ctx: $crate::RouteCtx, uuid: uuid::Uuid) -> $crate::Result<()> {
        $ident::db_remove(&uuid)
      }

      #[qubit_macros::handler(mutation)]
      async fn put(_ctx: $crate::RouteCtx, mut value: $ident) -> $crate::Result<$ident> {
        $ident::db_put(&mut value)?;
        Ok(value)
      }

      $crate::make_router!(
        get,
        ids,
        put,
        remove,
        $($other),*
      );
    }
  };
}
