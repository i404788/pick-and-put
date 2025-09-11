#[macro_export]
macro_rules! make_db_routes {
  ($ident: ident $(, $other: ident)*) => {
    ::pastey::paste! {
      use $crate::database::DatabaseEntryDb;

      trait __AssertImpl: $crate::database::DatabaseEntry {}
      impl __AssertImpl for $ident {}

      #[qubit::handler(query)]
      fn get(_ctx: $crate::RouteCtx, uuid: uuid::Uuid) -> $crate::Result<$ident> {
        $ident::db_get(&uuid)
      }

      #[qubit::handler(query, name = "getAll")]
      fn get_all(_ctx: $crate::RouteCtx) -> $crate::Result<Vec<$ident>> {
        $ident::db_get_all()
      }

      #[qubit::handler(query)]
      async fn ids(_ctx: $crate::RouteCtx, ) -> $crate::Result<Vec<uuid::Uuid>> {
        $ident::db_list_ids()
      }

      #[qubit::handler(mutation)]
      async fn remove(_ctx: $crate::RouteCtx, uuid: uuid::Uuid) -> $crate::Result<()> {
        $ident::db_remove(&uuid)
      }

      #[qubit::handler(mutation)]
      async fn put(_ctx: $crate::RouteCtx, mut value: $ident) -> $crate::Result<$ident> {
        $ident::db_put(&mut value)?;
        Ok(value)
      }

      $crate::make_router!(
        get,
        get_all,
        ids,
        put,
        remove,
        $($other),*
      );
    }
  };
}
