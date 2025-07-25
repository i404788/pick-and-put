use crate::PnpError;
use crate::router::images::ImageQoi;

use imageproc::image::GrayImage;
use imageproc::image::{self, DynamicImage};

#[qubit::ts]
#[derive(Debug, Clone, serde::Deserialize, serde::Serialize)]
pub struct ImageWebp {
  pub size: usize,
  pub data: Vec<u8>,
}

impl TryFrom<fjall::Slice> for ImageWebp {
  type Error = PnpError;

  fn try_from(data: fjall::Slice) -> Result<Self, PnpError> {
    let qoi: ImageQoi = data.try_into()?;
    let image: GrayImage = qoi.try_into()?;
    image.try_into()
  }
}

impl From<ImageQoi> for fjall::Slice {
  fn from(qoi: ImageQoi) -> Self {
    qoi.data.into()
  }
}

impl TryFrom<GrayImage> for ImageWebp {
  type Error = PnpError;

  fn try_from(captured: GrayImage) -> Result<Self, PnpError> {
    let mut bytes: Vec<u8> = Vec::new();
    let mut cursor = std::io::Cursor::new(&mut bytes);

    captured
      .write_to(&mut cursor, image::ImageFormat::WebP)
      .map_err(|e| PnpError::ImageConversion(e.to_string()))?;

    Ok(Self {
      size: captured.width() as usize,
      data: bytes,
    })
  }
}

impl TryInto<GrayImage> for ImageWebp {
  type Error = PnpError;

  fn try_into(mut self) -> Result<GrayImage, Self::Error> {
    let mut input = std::io::Cursor::new(&mut self.data);

    let decoder = image::codecs::webp::WebPDecoder::new(&mut input)
      .map_err(|e| PnpError::ImageConversion(e.to_string()))?;

    let image =
      DynamicImage::from_decoder(decoder).map_err(|e| PnpError::ImageConversion(e.to_string()))?;

    Ok(image.to_luma8())
  }
}
