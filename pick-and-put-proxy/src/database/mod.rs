use crate::images::{ImageRef, image_persist, image_remove};

pub(crate) mod attached_nozzles;
pub(crate) mod components;
pub(crate) mod feeder_params;
pub(crate) mod file;
pub(crate) mod program;
pub(crate) mod tray;

pub use attached_nozzles::*;
pub use components::*;
pub use feeder_params::*;
pub use file::*;
pub use program::*;
pub use tray::*;

pub trait DatabaseEntry: serde::de::DeserializeOwned + serde::Serialize {
  const PARTITION: &'static str;

  fn get_id(&self) -> uuid::Uuid;
  #[allow(unused)]
  fn set_id(&mut self, id: uuid::Uuid);

  fn image_refs(&mut self) -> Vec<&mut ImageRef> {
    vec![]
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

  fn db_get_maybe(id: &uuid::Uuid) -> crate::Result<Option<Self>> {
    let Some(data) = Self::db().get(id.to_string())? else {
      return Ok(None);
    };

    Ok(Some(Self::from_fjall(data)?))
  }

  fn db_put(&mut self) -> crate::Result<()> {
    let id = self.get_id().to_string();
    let mut new_images = self.image_refs();
    for image_ref in new_images.iter_mut() {
      image_persist(image_ref)?;
    }

    // TODO: Maybe a prettier way of handling this?
    if let Some(old) = Self::db().get(&id)? {
      let mut old = Self::from_fjall(old)?;
      for image_ref in old.image_refs() {
        if new_images.iter().any(|new| new.id == image_ref.id) {
          continue; // Skip if the image is still referenced
        }

        image_remove(image_ref)?;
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
      Ok(ref mut entry) => {
        for image_ref in entry.image_refs() {
          image_remove(image_ref)?;
        }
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

pub fn router() -> ::qubit::Router<crate::RouteCtx> {
  ::qubit::Router::new()
    .nest("components", components::router())
    .nest("attached_nozzles", attached_nozzles::router())
    .nest("feeder_params", feeder_params::router())
    .nest("files", file::router())
    .nest("programs", program::router())
    .nest("trays", tray::router())
}
