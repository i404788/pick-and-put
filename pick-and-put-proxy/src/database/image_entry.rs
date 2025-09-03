use image::{DynamicImage, GrayImage};
use uuid::Uuid;

use crate::camera::side_aware_flip;
use crate::{PnpError, database::DatabaseEntry};

#[derive(Debug, Clone, serde::Deserialize, serde::Serialize)]
#[serde(rename_all = "camelCase")]
#[qubit::ts]
pub struct ImageEntry {
  pub id: uuid::Uuid,
  pub temp: bool,
  pub width: u32,
  pub height: u32,
}

impl ImageEntry {
  pub fn mark_temp(uuid: &uuid::Uuid) -> Result<ImageEntry, PnpError> {
    ImageEntry::db_mod(uuid, |f| f.temp = true)
  }

  pub fn mark_permanent(uuid: &uuid::Uuid) -> Result<ImageEntry, PnpError> {
    ImageEntry::db_mod(uuid, |f| f.temp = false)
  }

  fn path(&self) -> String {
    format!("uploads/images/{}.webp", self.id)
  }

  pub fn get_dynamic_image(&self) -> crate::Result<DynamicImage> {
    image::open(self.path()).map_err(|e| PnpError::ImageOpen {
      path: self.path(),
      message: e.to_string(),
    })
  }

  pub fn set_dynamic_image(&mut self, image: DynamicImage) {
    image
      .save(self.path())
      .expect("Failed to save image to disk");
  }

  pub fn upload(image: impl Into<DynamicImage>) -> Self {
    let image: DynamicImage = image.into();
    let entry = Self {
      id: uuid::Uuid::new_v4(),
      height: image.height(),
      width: image.width(),
      temp: true,
    };

    image
      .save(entry.path())
      .expect("Failed to save image to disk");

    entry.db_put().expect("Failed to save ImageEntry");
    entry
  }
}

impl DatabaseEntry for ImageEntry {
  const PARTITION: &'static str = "images";

  fn get_id(&self) -> uuid::Uuid {
    self.id
  }

  fn set_id(&mut self, id: uuid::Uuid) {
    self.id = id;
  }

  fn before_remove(&self) {
    std::fs::remove_file(self.path()).expect("Failed to remove image file");
  }
}

impl From<crate::camera::CapturedImage> for ImageEntry {
  fn from(value: crate::camera::CapturedImage) -> Self {
    let mut pixels = Vec::new();
    for cursor in 0..value.size {
      pixels.extend_from_slice(&value.rows[cursor][0..value.size]);
    }

    let size = value.size as u32;
    let mut image = GrayImage::from_vec(size, size, pixels).unwrap();

    side_aware_flip(value.side, &mut image);
    ImageEntry::upload(image)
  }
}

impl<T: Into<DynamicImage>> From<T> for ImageEntry {
  fn from(value: T) -> Self {
    ImageEntry::upload(value)
  }
}

#[qubit::handler(query, name = "getWebP")]
pub fn get_webp(_ctx: crate::RouteCtx, uuid: Uuid) -> crate::Result<Vec<u8>> {
  let mut bytes: Vec<u8> = Vec::new();
  let mut cursor = std::io::Cursor::new(&mut bytes);

  let image = ImageEntry::db_get(&uuid)?;

  // let size = image.width / 2;

  image
    .get_dynamic_image()?
    // .resize(size, size, image::imageops::FilterType::Nearest)
    .write_to(&mut cursor, image::ImageFormat::WebP)
    .map_err(|e| PnpError::ImageConversion(format!("GrayImage into WebP: {e}")))?;

  Ok(bytes)
}

#[qubit::handler(query, name = "getUrl")]
pub fn get_url(_ctx: crate::RouteCtx, uuid: Uuid) -> crate::Result<String> {
  let image = ImageEntry::db_get(&uuid)?;
  Ok(image.path().replace("uploads/", "/files/"))
}

use crate::database::DatabaseEntryDb;

#[qubit::handler(query)]
fn get(_ctx: crate::RouteCtx, uuid: uuid::Uuid) -> crate::Result<ImageEntry> {
  ImageEntry::db_get(&uuid)
}

#[qubit::handler(query)]
async fn ids(_ctx: crate::RouteCtx) -> crate::Result<Vec<uuid::Uuid>> {
  ImageEntry::db_list_ids()
}

#[qubit::handler(mutation)]
async fn remove(_ctx: crate::RouteCtx, uuid: uuid::Uuid) -> crate::Result<()> {
  ImageEntry::db_remove(&uuid)
}

crate::make_router!(get, ids, remove, get_url, get_webp);
