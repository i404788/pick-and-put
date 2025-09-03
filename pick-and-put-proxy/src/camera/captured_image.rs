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

impl CapturedImage {
  pub fn to_standardized(self) -> GrayImage {
    self.try_into().unwrap()
  }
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

/// Flip the image so that it aligns with the same
/// perspective as the user standing in front
///
/// So topleft is x 0 and y 512 (same as head)
pub fn side_aware_flip(side: CameraSide, image: &mut image::GrayImage) {
  match side {
    CameraSide::Left | CameraSide::Right => {
      image::imageops::flip_horizontal_in_place(image);
      image::imageops::flip_vertical_in_place(image);
    }
    CameraSide::Back => {
      image::imageops::flip_vertical_in_place(image);
    }
    CameraSide::Front => {
      image::imageops::flip_horizontal_in_place(image);
    }
  }
}
