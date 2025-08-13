use std::sync::LazyLock;

use fjall::{Config, Keyspace};

use crate::PnpError;

const FOLDER: &str = "./data";

pub static KEYSPACE: LazyLock<Keyspace> =
  LazyLock::new(|| Config::new(FOLDER).open().expect("Failed to open keyspace"));

pub fn get_singleton_partition() -> fjall::PartitionHandle {
  KEYSPACE
    .open_partition("singletons", fjall::PartitionCreateOptions::default())
    .expect("Failed to open partition")
}

#[macro_export]
macro_rules! make_db {
  (fn use_db($partition: literal)) => {
    fn use_db() -> fjall::PartitionHandle {
      $crate::keyspace::KEYSPACE
        .open_partition($partition, fjall::PartitionCreateOptions::default())
        .expect("Failed to open partition")
    }
  };
}

#[macro_export]
macro_rules! impl_serialization {
  ($ident: ident) => {
    impl From<fjall::UserValue> for $ident {
      fn from(value: fjall::UserValue) -> Self {
        $crate::keyspace::deserialize(&value).expect("Could not Deserialize")
      }
    }

    impl From<$ident> for fjall::UserValue {
      fn from(value: $ident) -> Self {
        $crate::keyspace::serialize(&value).expect("Could not Serialize")
      }
    }
  };
}

pub fn serialize<T: serde::Serialize>(value: &T) -> crate::Result<fjall::UserValue> {
  let mut bytes = Vec::new();
  ciborium::into_writer(value, &mut bytes).map_err(|e| PnpError::Serialize(e.to_string()))?;
  Ok(bytes.into())
}

pub fn deserialize<T: serde::de::DeserializeOwned>(bytes: &fjall::UserValue) -> crate::Result<T> {
  ciborium::from_reader(&bytes[..]).map_err(|e| PnpError::Deserialize(e.to_string()))
}
