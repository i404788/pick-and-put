use image::{ColorType, DynamicImage, GrayImage};
use serde::de::value::Error;
use uuid::Uuid;

use crate::{PnpError, database::DatabaseEntry, make_db_routes};

#[non_exhaustive]
#[qubit::ts]
#[derive(serde::Deserialize, serde::Serialize)]
#[serde(remote = "ColorType")]
enum ColorTypeDef {
  L8,
  La8,
  Rgb8,
  Rgba8,
  L16,
  La16,
  Rgb16,
  Rgba16,
  Rgb32F,
  Rgba32F,
}

#[derive(Debug, Clone, serde::Deserialize, serde::Serialize)]
#[serde(rename_all = "camelCase")]
#[qubit::ts]
pub struct ImageEntry {
  pub id: uuid::Uuid,
  pub temp: bool,

  pub width: u32,
  pub height: u32,

  #[serde(with = "ColorTypeDef")]
  #[ts(as = "ColorTypeDef")]
  pub color: ColorType,

  #[ts(skip)]
  pub data: Vec<u8>,
}

impl ImageEntry {
  pub fn and_put(self) -> Self {
    self.db_put().expect("Failed to save ImageEntry");
    self
  }

  pub fn convert_rgba(&mut self) {
    let img = self.get_dynamic_image();
    self.color = ColorType::Rgba8;
    self.data = img.into_rgba8().into_raw();
  }

  pub fn remove_data<E, F: TryInto<Self, Error = E>>(res: Result<F, E>) -> Result<Self, E> {
    match res {
      Err(e) => Err(e),
      Ok(entry) => {
        let mut entry: Self = entry.try_into()?;
        entry.data = Vec::with_capacity(0);
        Ok(entry)
      }
    }
  }

  pub fn mark_temp(uuid: &uuid::Uuid) -> Result<ImageEntry, PnpError> {
    ImageEntry::db_mod(uuid, |f| f.temp = true)
  }

  pub fn mark_permanent(uuid: &uuid::Uuid) -> Result<ImageEntry, PnpError> {
    ImageEntry::db_mod(uuid, |f| f.temp = false)
  }

  pub fn get_dynamic_image(&self) -> DynamicImage {
    use image::*;
    let data = self.data.clone();

    match self.color {
      ColorType::L8 => {
        DynamicImage::ImageLuma8(GrayImage::from_vec(self.width, self.height, data).unwrap())
      }
      ColorType::La8 => {
        DynamicImage::ImageLumaA8(GrayAlphaImage::from_vec(self.width, self.height, data).unwrap())
      }
      ColorType::Rgb8 => {
        DynamicImage::ImageRgb8(RgbImage::from_vec(self.width, self.height, data).unwrap())
      }
      ColorType::Rgba8 => {
        DynamicImage::ImageRgba8(RgbaImage::from_vec(self.width, self.height, data).unwrap())
      }

      color => todo!("unsupported {color:?}"),
    }
  }

  pub fn set_dynamic_image(&mut self, image: DynamicImage) {
    self.color = image.color();
    self.width = image.width();
    self.height = image.height();
    self.data = image.into_bytes();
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
}

impl From<ImageEntry> for DynamicImage {
  fn from(value: ImageEntry) -> Self {
    value.get_dynamic_image()
  }
}

impl From<DynamicImage> for ImageEntry {
  fn from(value: DynamicImage) -> Self {
    Self {
      id: uuid::Uuid::new_v4(),
      color: value.color(),
      width: value.width(),
      height: value.height(),
      data: value.into_bytes(),
      temp: true,
    }
    .and_put()
  }
}

impl TryFrom<crate::camera::CapturedImage> for ImageEntry {
  type Error = crate::PnpError;

  fn try_from(value: crate::camera::CapturedImage) -> Result<Self, Self::Error> {
    let mut pixels = Vec::new();
    for cursor in 0..value.size {
      pixels.extend_from_slice(&value.rows[cursor][0..value.size]);
    }

    let size = value.size as u32;
    Ok(
      ImageEntry {
        id: uuid::Uuid::new_v4(),
        color: image::ColorType::L8,
        data: pixels,
        height: size,
        width: size,
        temp: true,
      }
      .and_put(),
    )
  }
}

impl From<GrayImage> for ImageEntry {
  fn from(value: GrayImage) -> Self {
    Self {
      id: uuid::Uuid::new_v4(),
      color: ColorType::L8,
      width: value.width(),
      height: value.height(),
      data: value.into_raw(),
      temp: true,
    }
    .and_put()
  }
}

#[qubit_macros::handler(query)]
pub fn getWebP(_ctx: crate::RouteCtx, uuid: Uuid) -> crate::Result<Vec<u8>> {
  let mut bytes: Vec<u8> = Vec::new();
  let mut cursor = std::io::Cursor::new(&mut bytes);

  let image = ImageEntry::db_get(&uuid)?;

  let size = image.width / 2;

  DynamicImage::from(image)
    .resize(size, size, image::imageops::FilterType::Nearest)
    .write_to(&mut cursor, image::ImageFormat::WebP)
    .map_err(|e| PnpError::ImageConversion(format!("GrayImage into WebP: {e}")))?;

  Ok(bytes)
}

use crate::database::DatabaseEntryDb;

#[qubit_macros::handler(query)]
fn get(_ctx: crate::RouteCtx, uuid: uuid::Uuid) -> crate::Result<ImageEntry> {
  let mut entry = ImageEntry::db_get(&uuid)?;
  entry.data = Vec::with_capacity(0);
  Ok(entry)
}

#[qubit_macros::handler(query)]
async fn ids(_ctx: crate::RouteCtx) -> crate::Result<Vec<uuid::Uuid>> {
  ImageEntry::db_list_ids()
}

#[qubit_macros::handler(mutation)]
async fn remove(_ctx: crate::RouteCtx, uuid: uuid::Uuid) -> crate::Result<()> {
  ImageEntry::db_remove(&uuid)
}

crate::make_router!(get, ids, remove, getWebP);
