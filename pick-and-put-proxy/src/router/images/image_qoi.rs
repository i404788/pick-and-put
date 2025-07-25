use crate::PnpError;

use imageproc::image::GrayImage;
use imageproc::image::{self, DynamicImage};

#[qubit::ts]
#[derive(Debug, Clone, serde::Deserialize, serde::Serialize)]
pub struct ImageQoi {
  pub data: Vec<u8>,
}

impl TryFrom<fjall::Slice> for ImageQoi {
  type Error = PnpError;

  fn try_from(data: fjall::Slice) -> Result<Self, PnpError> {
    Ok(Self {
      data: data.to_vec(),
    })
  }
}

impl TryFrom<crate::router::camera::CapturedImage> for ImageQoi {
  type Error = PnpError;

  fn try_from(captured: crate::router::camera::CapturedImage) -> Result<Self, PnpError> {
    let grayimage: GrayImage = captured.try_into()?;
    grayimage.try_into()
  }
}

impl TryFrom<GrayImage> for ImageQoi {
  type Error = PnpError;

  fn try_from(captured: GrayImage) -> Result<Self, PnpError> {
    let mut bytes: Vec<u8> = Vec::new();
    let mut cursor = std::io::Cursor::new(&mut bytes);

    captured
      .write_to(&mut cursor, image::ImageFormat::WebP)
      .map_err(|e| PnpError::ImageConversion(e.to_string()))?;

    Ok(Self { data: bytes })
  }
}

impl TryInto<GrayImage> for ImageQoi {
  type Error = PnpError;

  fn try_into(mut self) -> Result<GrayImage, Self::Error> {
    let mut input = std::io::Cursor::new(&mut self.data);

    let decoder = image::codecs::qoi::QoiDecoder::new(&mut input)
      .map_err(|e| PnpError::ImageConversion(e.to_string()))?;

    let image =
      DynamicImage::from_decoder(decoder).map_err(|e| PnpError::ImageConversion(e.to_string()))?;

    Ok(image.to_luma8())
  }
}
