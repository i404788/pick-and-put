mod image_data;
mod image_ref;
mod image_routes;
mod image_webp;

pub mod routes {
  pub use super::image_routes::*;
}

pub use image_data::*;
pub use image_ref::*;
pub use image_webp::*;
use log::info;

use crate::{PnpError, make_db};

make_db!(fn use_db("images"));

pub fn image_get(image: ImageRef) -> crate::Result<ImageData> {
  Ok(
    use_db()
      .get(image.key())?
      .ok_or(PnpError::KeyNotFound {
        key: image.id.to_string(),
      })?
      .into(),
  )
}

pub fn image_remove(image: ImageRef) -> crate::Result<()> {
  use_db().get(image.key())?.ok_or(PnpError::KeyNotFound {
    key: image.id.to_string(),
  })?;

  Ok(())
}
/// Saves the image to the database and returns a reference to it.
///
/// Note: The image is **always** stored as a temporary image.
/// Use `image_persist` to persist the image.
///
pub fn image_save(image: ImageData) -> crate::Result<ImageRef> {
  let db = use_db();
  let uuid = uuid::Uuid::new_v4();
  let image_ref = ImageRef {
    id: uuid,
    temp: true,
  };

  db.insert(image_ref.key(), image)?;
  Ok(image_ref)
}

pub fn image_persist(image: ImageRef) -> crate::Result<()> {
  let value = image_get(image)?;
  image_remove(image)?;
  use_db().insert(image.key(), value)?;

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
