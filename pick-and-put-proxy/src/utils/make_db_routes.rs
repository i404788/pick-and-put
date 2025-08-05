#[macro_export]
macro_rules! make_db_routes {
  ($ident: ident) => {
    ::pastey::paste! {
      use $crate::database::DatabaseEntryDb;

      trait __AssertImpl: $crate::database::DatabaseEntry {}
      impl __AssertImpl for $ident {}

      #[qubit_macros::handler(query)]
      fn [<db_ $ident:snake:lower _get>](_ctx: $crate::RouteCtx, uuid: uuid::Uuid) -> $crate::Result<$ident> {
        $ident::db_get(&uuid)
      }

      #[qubit_macros::handler(query)]
      async fn [<db_ $ident:snake:lower _list_ids>](_ctx: $crate::RouteCtx, ) -> $crate::Result<Vec<uuid::Uuid>> {
        $ident::db_list_ids()
      }

      #[qubit_macros::handler(mutation)]
      async fn [<db_ $ident:snake:lower _remove>](_ctx: $crate::RouteCtx, uuid: uuid::Uuid) -> $crate::Result<()> {
        $ident::db_remove(&uuid)
      }

      #[qubit_macros::handler(mutation)]
      async fn [<db_ $ident:snake:lower _put>](_ctx: $crate::RouteCtx, mut value: $ident) -> $crate::Result<()> {
        $ident::db_put(&mut value)
      }

      $crate::make_router!(
        [<db_ $ident:snake:lower _get>],
        [<db_ $ident:snake:lower _list_ids>],
        [<db_ $ident:snake:lower _remove>],
        [<db_ $ident:snake:lower _put>]
      );
    }
  };
}
