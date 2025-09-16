#[macro_export]
macro_rules! make_feox_db_routes {
  ($ident: ident, $key: tt $(, $other: ident)*) => {
    ::pastey::paste! {

      trait __AssertImpl: feox_db::DatabaseModel {}
      impl __AssertImpl for $ident {}

      #[qubit::handler(query)]
      fn get(_ctx: $crate::RouteCtx, uuid: String) -> $crate::Result<$ident> {
        let table = feox_db::Table::<$ident>::new();
        Ok(table.get_one(ulid::Ulid::from_string(&uuid)?)?.unarchived()?)
      }

      #[qubit::handler(query, name = "getAll")]
      fn get_all(_ctx: $crate::RouteCtx) -> $crate::Result<Vec<$ident>> {
        let table = feox_db::Table::<$ident>::new();
        Ok(table.iter().map(|v| v.unarchived().unwrap()).collect())
      }

      #[qubit::handler(query)]
      async fn ids(_ctx: $crate::RouteCtx, ) -> $crate::Result<Vec<String>> {
        let table = feox_db::Table::<$ident>::new();
        Ok(table.iter_keys().map(|v| Ulid::try_from(v).unwrap().into()).collect())
      }

      #[qubit::handler(mutation)]
      async fn remove(_ctx: $crate::RouteCtx, uuid: String) -> $crate::Result<()> {
        let table = feox_db::Table::<$ident>::new();
        Ok(table.delete_one(ulid::Ulid::from_string(&uuid)?)?)
      }

      #[qubit::handler(mutation)]
      async fn insert_ulid(_ctx: $crate::RouteCtx, value: $ident) -> $crate::Result<String> {
        let new_key = ulid::Ulid::default();
        let table = feox_db::Table::<$ident>::new();
        table.set_one(new_key, &value)?;
        Ok(new_key.into())
      }

      #[qubit::handler(mutation)]
      async fn set(_ctx: $crate::RouteCtx, uuid: String, value: $ident) -> $crate::Result<()> {
        let table = feox_db::Table::<$ident>::new();
        Ok(table.set_one(ulid::Ulid::from_string(&uuid)?, &value)?)
      }

      $crate::make_router!(
        get,
        get_all,
        ids,
        set,
        insert_ulid,
        remove,
        $($other),*
      );
    }
  };
}
