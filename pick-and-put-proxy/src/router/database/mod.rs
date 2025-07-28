use crate::router::images::{ImageRef, image_persist, image_remove};

pub mod components;
pub mod feeder_params;
pub mod nozzles;

pub trait DatabaseEntry: serde::de::DeserializeOwned + serde::Serialize {
  const PARTITION: &'static str;

  fn get_id(&self) -> uuid::Uuid;
  fn set_id(&mut self, id: uuid::Uuid);

  fn image_refs<'a>(&'a mut self) -> impl Iterator<Item = &'a mut ImageRef> {
    [].into_iter()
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
    let data = Self::db().get(id)?.ok_or(crate::PnpError::KeyNotFound {
      key: id.to_string(),
    })?;

    Self::from_fjall(data)
  }

  fn db_put(&mut self) -> crate::Result<()> {
    for image_ref in self.image_refs() {
      image_persist(image_ref)?;
    }

    // TODO: Maybe a prettier way of handling this?
    if let Some(old) = Self::db().get(self.get_id().to_string())? {
      let mut old = Self::from_fjall(old)?;
      for image_ref in old.image_refs() {
        if self.image_refs().any(|r| r.id == image_ref.id) {
          continue; // Skip if the image is still referenced
        }

        image_remove(image_ref)?;
      }
    };

    let data = Self::into_fjall(self)?;
    Self::db().insert(self.get_id().to_string(), data)?;

    Ok(())
  }

  fn db_remove(&mut self) -> crate::Result<()> {
    for image_ref in self.image_refs() {
      image_remove(image_ref)?;
    }

    Self::db().remove(self.get_id().to_string())?;
    Ok(())
  }

  fn db_list() -> crate::Result<Vec<uuid::Uuid>> {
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
