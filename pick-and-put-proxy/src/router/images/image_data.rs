use crate::{PnpError, impl_serialization};

use imageproc::image::GrayImage;

#[qubit::ts]
#[derive(Debug, Clone, serde::Deserialize, serde::Serialize)]
pub struct ImageData {
  pub height: usize,
  pub width: usize,
  pub data: Vec<u8>,
}

impl_serialization!(ImageData);

impl TryFrom<crate::router::camera::CapturedImage> for ImageData {
  type Error = PnpError;

  fn try_from(captured: crate::router::camera::CapturedImage) -> Result<Self, PnpError> {
    let grayimage: GrayImage = captured.try_into()?;
    grayimage.try_into()
  }
}

impl TryFrom<GrayImage> for ImageData {
  type Error = crate::PnpError;

  fn try_from(image: GrayImage) -> crate::Result<Self> {
    Ok(Self {
      height: image.height() as usize,
      width: image.width() as usize,
      data: image.to_vec(),
    })
  }
}

impl TryFrom<ImageData> for GrayImage {
  type Error = crate::PnpError;

  fn try_from(value: ImageData) -> crate::Result<Self> {
    Self::from_vec(value.width as u32, value.height as u32, value.data).ok_or(
      PnpError::ImageConversion("Invalid data length from ImageData to GrayImage".to_string()),
    )
  }
}
