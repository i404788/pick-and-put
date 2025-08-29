use image::{ColorType, DynamicImage, GenericImage};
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

  #[serde(skip)]
  pub data: Vec<u8>,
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
    use image::*;

    match value.color {
      ColorType::L8 => DynamicImage::ImageLuma8(
        GrayImage::from_vec(value.width, value.height, value.data).unwrap(),
      ),
      ColorType::La8 => DynamicImage::ImageLumaA8(
        GrayAlphaImage::from_vec(value.width, value.height, value.data).unwrap(),
      ),
      ColorType::Rgb8 => {
        DynamicImage::ImageRgb8(RgbImage::from_vec(value.width, value.height, value.data).unwrap())
      }
      ColorType::Rgba8 => DynamicImage::ImageRgba8(
        RgbaImage::from_vec(value.width, value.height, value.data).unwrap(),
      ),

      color => todo!("unsupported {color:?}"),
    }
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

make_db_routes!(ImageEntry, getWebP);
