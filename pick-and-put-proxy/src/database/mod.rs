pub(crate) mod comp_def;
pub(crate) mod image_entry;
pub(crate) mod nozzle_def;
pub(crate) mod program_def;
pub(crate) mod tray;

pub use comp_def::*;
pub use image_entry::*;
pub use nozzle_def::*;
pub use program_def::*;
pub use tray::*;

pub trait DatabaseEntry: serde::de::DeserializeOwned + serde::Serialize {
  const PARTITION: &'static str;

  fn get_id(&self) -> uuid::Uuid;
  #[allow(unused)]
  fn set_id(&mut self, id: uuid::Uuid);

  fn image_ids(&self) -> impl Iterator<Item = &uuid::Uuid> {
    [].iter()
  }

  fn before_remove(&self) {
    // Default implementation does nothing.
    // Can be overridden by types that need to do something on removal.
  }
}

pub trait DatabaseEntryDb: DatabaseEntry {
  fn db() -> fjall::PartitionHandle {
    crate::keyspace::KEYSPACE
      .open_partition(Self::PARTITION, fjall::PartitionCreateOptions::default())
      .expect("Failed to open partition")
  }

  fn from_fjall(slice: fjall::Slice) -> crate::Result<Self> {
    crate::keyspace::deserialize(&slice)
  }

  fn into_fjall(value: &Self) -> crate::Result<fjall::Slice> {
    crate::keyspace::serialize(&value)
  }

  fn db_get(id: &uuid::Uuid) -> crate::Result<Self> {
    Self::db_get_maybe(id)?.ok_or(crate::PnpError::KeyNotFound {
      partition: Self::PARTITION,
      key: id.to_string(),
    })
  }

  fn db_get_all() -> crate::Result<Vec<Self>> {
    Self::db_list_ids()?
      .into_iter()
      .map(|id| Self::db_get(&id))
      .collect()
  }

  fn db_get_maybe(id: &uuid::Uuid) -> crate::Result<Option<Self>> {
    let Some(data) = Self::db().get(id.to_string())? else {
      return Ok(None);
    };

    Ok(Some(Self::from_fjall(data)?))
  }

  fn db_mod<F>(id: &uuid::Uuid, f: F) -> crate::Result<Self>
  where
    F: FnOnce(&mut Self),
    Self: Sized,
  {
    let mut entry = Self::db_get(id)?;
    f(&mut entry);
    entry.db_put()?;
    Ok(entry)
  }

  fn db_put(&self) -> crate::Result<()> {
    let id = self.get_id().to_string();
    let new_images = self.image_ids();
    for id in new_images {
      ImageEntry::mark_permanent(id)?;
    }

    // TODO: Maybe a prettier way of handling this?
    if let Some(old) = Self::db().get(&id)? {
      let old = Self::from_fjall(old)?;
      for image_id in old.image_ids() {
        if self.image_ids().any(|new| new == image_id) {
          continue; // Skip if the image is still referenced
        }

        ImageEntry::mark_temp(image_id)?;
      }
    }

    let data = Self::into_fjall(self)?;
    Self::db().insert(&id, data)?;

    Ok(())
  }

  fn db_remove(id: &uuid::Uuid) -> crate::Result<()> {
    match Self::db_get(id) {
      Err(e) => {
        log::error!("Failed to remove images of {id}: {e}");
      }
      Ok(ref entry) => {
        for id in entry.image_ids() {
          ImageEntry::mark_temp(id)?;
        }

        entry.before_remove();
      }
    };

    Self::db().remove(id.to_string())?;
    Ok(())
  }

  fn db_list_ids() -> crate::Result<Vec<uuid::Uuid>> {
    let mut keys = Vec::new();
    for key in Self::db().keys() {
      let key = key?;
      let key = String::from_utf8_lossy(&key);
      if let Ok(uuid) = uuid::Uuid::parse_str(&key) {
        keys.push(uuid);
      }
    }

    Ok(keys)
  }
}

impl<T> DatabaseEntryDb for T where T: DatabaseEntry {}

pub fn router() -> ::qubit::Router<()> {
  ::qubit::Router::new()
    .nest("compDefs", comp_def::router())
    .nest("nozzleDefs", nozzle_def::router())
    .nest("programDefs", program_def::router())
    .nest("images", image_entry::router())
    .nest("trays", tray::router())
}
