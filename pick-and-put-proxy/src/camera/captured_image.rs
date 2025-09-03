use imageproc::image::GrayImage;

use crate::CameraSide;

/// The absolute raw format of the captured image.
///
/// This is so we do not have to convert the image in between captures.
/// If for example we're capturing all the nozzles.
/// There needs to be no time between captures.
///
pub struct CapturedImage {
  pub size: usize,
  pub rows: Vec<u8>,
  pub side: CameraSide,
}

impl TryFrom<CapturedImage> for GrayImage {
  type Error = crate::PnpError;

  fn try_from(value: CapturedImage) -> Result<GrayImage, Self::Error> {
    let size = value.size as u32;
    let mut gray_image = GrayImage::from_vec(size, size, value.rows).ok_or(
      crate::PnpError::ImageConversion("Could not deserialize image".to_string()),
    )?;

    super::side_aware_flip(value.side, &mut gray_image);
    Ok(gray_image)
  }
}
