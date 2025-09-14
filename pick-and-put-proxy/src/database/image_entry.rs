use facet::Facet;
use feox_db::{DatabaseModel, Table};
use image::{DynamicImage, GrayImage};
use ulid::Ulid;
use uuid::Uuid;

use crate::PnpError;

#[derive(Debug, Clone, serde::Deserialize, serde::Serialize, Facet)]
#[serde(rename_all = "camelCase")]
#[qubit::ts]
pub struct ImageEntry {
  #[ts(as = "uuid::Uuid")]
  pub id: ulid::Ulid,
  pub temp: bool,
  pub width: u32,
  pub height: u32,
}

impl ImageEntry {
  pub fn mark_temp(uuid: &uuid::Uuid) -> Result<ImageEntry, PnpError> {
    let table = Table::<ImageEntry>::new();
    let id = ulid::Ulid::from(*uuid);
    let entry = table.get_one(id)?;
    let mut image = entry.unarchived()?;

    image.temp = true;

    table.set_one(id, &image)?;
    Ok(image)
  }

  pub fn mark_permanent(uuid: &uuid::Uuid) -> Result<ImageEntry, PnpError> {
    let table = Table::<ImageEntry>::new();
    let id = ulid::Ulid::from(*uuid);
    let entry = table.get_one(id)?;
    let mut image = entry.unarchived()?;

    image.temp = false;

    table.set_one(id, &image)?;
    Ok(image)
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
      id: ulid::Ulid::new(),
      height: image.height(),
      width: image.width(),
      temp: true,
    };

    image
      .save(entry.path())
      .expect("Failed to save image to disk");

    let table = Table::<Self>::new();
    table
      .set_one(entry.id, &entry)
      .expect("Failed to save ImageEntry");

    entry
  }
}

impl DatabaseModel for ImageEntry {
  fn partition() -> &'static str {
    "images"
  }

  fn pre_remove(key: feox_db::Key) {
    let table = Table::<Self>::new();
    let entry = table
      .get_one(key)
      .expect("Entry deleted before pre_remove hook");
    let entry = entry.unarchived().unwrap();
    std::fs::remove_file(entry.path()).expect("Failed to remove image file");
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

  let table = Table::<ImageEntry>::new();
  let entry = table.get_one(ulid::Ulid::from(uuid))?;
  let image = entry.unarchived()?;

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
  let table = Table::<ImageEntry>::new();
  let entry = table.get_one(ulid::Ulid::from(uuid))?;
  let image = entry.unarchived()?;

  Ok(image.path().replace("uploads/", "/files/"))
}

#[qubit::handler(query)]
fn get(_ctx: crate::RouteCtx, uuid: uuid::Uuid) -> crate::Result<ImageEntry> {
  let table = Table::<ImageEntry>::new();
  let entry = table.get_one(ulid::Ulid::from(uuid))?;
  Ok(entry.unarchived()?)
}

#[qubit::handler(query)]
async fn ids(_ctx: crate::RouteCtx) -> crate::Result<Vec<uuid::Uuid>> {
  let table = Table::<ImageEntry>::new();

  Ok(Result::from_iter(
    table
      .iter_keys()
      .map(|v| Ulid::try_from(v).map(|v| Uuid::from(v))),
  )?)
}

#[qubit::handler(mutation)]
async fn remove(_ctx: crate::RouteCtx, uuid: uuid::Uuid) -> crate::Result<()> {
  let table = Table::<ImageEntry>::new();

  Ok(table.delete_one(Ulid::from(uuid))?)
}

pub fn clean_temp_images() -> Result<(), PnpError> {
  let table = Table::<ImageEntry>::new();
  let mut count = 0;

  for entry in table.iter() {
    let image = entry.unarchived()?;
    if image.temp {
      table.delete_one(entry.key)?;
      count += 1
    }
  }

  log::info!("{count} temp images removed");
  Ok(())
}

crate::make_router!(get, ids, remove, get_url, get_webp);
