use imageproc::image::GrayImage;

/// The absolute raw format of the captured image.
///
/// This is so we do not have to convert the image in between captures.
/// If for example we're capturing all the nozzles.
/// There needs to be no time between captures.
///
pub struct CapturedImage {
  pub size: usize,
  pub rows: Box<[[u8; 960]; 960]>,
}

impl TryFrom<CapturedImage> for GrayImage {
  type Error = crate::PnpError;

  fn try_from(value: CapturedImage) -> Result<GrayImage, Self::Error> {
    let mut pixels = Vec::new();
    for cursor in 0..value.size {
      pixels.extend_from_slice(&value.rows[cursor][0..value.size]);
    }

    let size = value.size as u32;
    GrayImage::from_vec(size, size, pixels).ok_or(crate::PnpError::ImageConversion(
      "Could not deserialize image".to_string(),
    ))
  }
}
