use std::{cell::LazyCell, sync::LazyLock};

use fjall::{Config, Keyspace, PartitionCreateOptions, PartitionHandle};

const FOLDER: &str = "./data";

pub static KEYSPACE: LazyLock<Keyspace> =
  LazyLock::new(|| Config::new(FOLDER).open().expect("Failed to open keyspace"));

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
