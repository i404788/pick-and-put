mod image_data;
mod image_ref;
mod image_routes;
mod image_webp;

pub mod routes {
  pub use super::image_routes::*;
}

use image::{DynamicImage, GrayImage};
pub use image_data::*;
pub use image_ref::*;
pub use image_webp::*;
use log::info;
use nalgebra::Dynamic;

use crate::{
  PnpError,
  database::{DatabaseEntryDb, ImageEntry},
  make_db,
};

make_db!(fn use_db("images"));

pub fn image_get(image: &ImageRef) -> crate::Result<ImageData> {
  Ok(
    use_db()
      .get(image.key())?
      .ok_or(PnpError::KeyNotFound {
        partition: "images",
        key: image.id.to_string(),
      })?
      .into(),
  )
}

pub fn image_remove(image: &ImageRef) -> crate::Result<()> {
  Ok(use_db().remove(image.key())?)
}
/// Saves the image to the database and returns a reference to it.
///
/// Note: The image is **always** stored as a temporary image.
/// Use `image_persist` to persist the image.
///
pub fn image_save(image: ImageData) -> crate::Result<ImageRef> {
  let db = use_db();
  let uuid = uuid::Uuid::new_v4();
  let image_ref = ImageRef::temp(uuid);

  db.insert(image_ref.key(), image)?;
  Ok(image_ref)
}

pub fn image_persist(image_ref: &mut ImageRef) -> crate::Result<()> {
  if image_ref.temp == false {
    return Ok(()); // No need to persist if it's not temporary
  }

  let image_data = image_get(image_ref)?;
  image_remove(image_ref)?;

  image_ref.temp = false;
  use_db().insert(image_ref.key(), image_data)?;

  Ok(())
}

pub fn image_migrate() -> Result<(), PnpError> {
  let db = use_db();
  let mut count = 0;
  for kv in db.iter() {
    let (key, value) = kv?;

    let key = String::from_utf8(key.to_vec()).unwrap();
    let (_, uuid) = key.split_once(":").unwrap();
    let data: ImageData = value.into();
    let grayimage: GrayImage = data.try_into().unwrap();
    let image: DynamicImage = grayimage.into();
    let mut image_entry: ImageEntry = image.into();
    image_entry.id = uuid::Uuid::parse_str(uuid).unwrap();
    image_entry.db_put().unwrap();

    count += 1;
  }

  info!("Cleaned up {count} temporary images");
  Ok(())
}
pub fn image_clean_temp() -> Result<(), PnpError> {
  let db = use_db();
  let mut count = 0;
  for kv in db.prefix("temp:") {
    let key = kv?.0;
    db.remove(key)?;
    count += 1;
  }

  info!("Cleaned up {count} temporary images");
  Ok(())
}
