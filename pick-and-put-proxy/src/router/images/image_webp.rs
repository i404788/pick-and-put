use crate::PnpError;
use crate::router::images::ImageData;

use imageproc::image::GrayImage;
use imageproc::image::{self, DynamicImage};

#[qubit::ts]
#[derive(Debug, Clone, serde::Deserialize, serde::Serialize)]
pub struct ImageWebp {
  pub size: usize,
  pub data: Vec<u8>,
}

impl TryFrom<ImageData> for ImageWebp {
  type Error = PnpError;

  fn try_from(image: ImageData) -> Result<Self, PnpError> {
    let image: GrayImage = image.try_into()?;
    image.try_into()
  }
}

impl TryFrom<GrayImage> for ImageWebp {
  type Error = PnpError;

  fn try_from(captured: GrayImage) -> Result<Self, PnpError> {
    let mut bytes: Vec<u8> = Vec::new();
    let mut cursor = std::io::Cursor::new(&mut bytes);

    captured
      .write_to(&mut cursor, image::ImageFormat::WebP)
      .map_err(|e| PnpError::ImageConversion(format!("GrayImage into WebP: {e}")))?;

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
      .map_err(|e| PnpError::ImageConversion(format!("WebP decoder: {e}")))?;

    let image = DynamicImage::from_decoder(decoder)
      .map_err(|e| PnpError::ImageConversion(format!("WebP into GrayImage: {e}")))?;

    Ok(image.to_luma8())
  }
}
