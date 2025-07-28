#[macro_export]
macro_rules! impl_database {
  (trait $ident: ident {
    partition: $partition: literal,
    fn_name: $fn_name: ident,
    $(before_put_fn: $before_put_fn: ident,)?
    $(after_rm_fn: $after_rm_fn: ident,)?
  }) => {
    ::paste::paste! {
      fn use_db() -> fjall::PartitionHandle {
        $crate::keyspace::KEYSPACE
          .open_partition($partition, fjall::PartitionCreateOptions::default())
          .expect("Failed to open partition")
      }

      pub fn [<get_ $fn_name>] (uuid: uuid::Uuid) -> $crate::Result<$ident> {
        let entry = use_db().get(uuid.to_string())?.ok_or($crate::PnpError::KeyNotFound {
          key: uuid.to_string(),
        })?;

        Ok(entry.into())
      }

      pub fn [<remove_ $fn_name>] (uuid: uuid::Uuid) -> $crate::Result<()> {
        use_db().remove(uuid.to_string())?;
        Ok(())
      }

      #[allow(unused_mut)]
      pub fn [<put_ $fn_name>] (mut value: $ident) -> $crate::Result<()> {
        $($before_put_fn(&mut value)?;)?

        let key = value.id.to_string();
        Ok(use_db().insert(key, value)?)
      }

      pub fn [<list_ $fn_name _ids>] () -> $crate::Result<Vec<uuid::Uuid>> {
        let mut keys: Vec<uuid::Uuid> = Vec::new();
        for key in use_db().keys() {
          let key = key?;
          let key = String::from_utf8_lossy(&key);
          if let Ok(uuid) = uuid::Uuid::parse_str(&key) {
            keys.push(uuid);
          }
        };

        Ok(keys)
      }

      pub mod routes {
        use super::*;

        #[qubit_macros::handler(query)]
        pub fn [<get_ $fn_name>](_ctx: $crate::RouteCtx, uuid: uuid::Uuid) -> $crate::Result<$ident> {
          super::[<get_ $fn_name>] (uuid)
        }

        #[qubit_macros::handler(mutation)]
        pub async fn [<remove_ $fn_name>](_ctx: $crate::RouteCtx, uuid: uuid::Uuid) -> $crate::Result<()> {
          super::[<remove_ $fn_name>] (uuid)
        }

        #[qubit_macros::handler(mutation)]
        pub async fn [<put_ $fn_name>](_ctx: $crate::RouteCtx, value: $ident) -> $crate::Result<()> {
          super::[<put_ $fn_name>] (value)
        }

        #[qubit_macros::handler(mutation)]
        pub async fn [<list_ $fn_name _ids>](_ctx: $crate::RouteCtx, ) -> $crate::Result<Vec<uuid::Uuid>> {
          super::[<list_ $fn_name _ids>] ()
        }
      }
    }
  };
}
