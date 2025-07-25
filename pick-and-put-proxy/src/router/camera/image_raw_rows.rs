use std::path::Path;

use imageproc::{
  drawing::draw_line_segment_mut,
  image::{DynamicImage, GrayImage, Rgb, RgbImage},
};

use crate::PnpError;

pub struct ImageRawRows {
  pub size: usize,
  pub raw: Box<[[u8; 960]; 960]>,
}

impl ImageRawRows {
  fn get_raw_vec(&self) -> Vec<u8> {
    let mut out = Vec::new();
    for cursor in 0..self.size {
      out.extend_from_slice(&self.raw[cursor][0..self.size]);
    }

    out
  }

  pub fn get_gray_image(&self) -> GrayImage {
    let mut pixels = Vec::new();
    for cursor in 0..self.size {
      pixels.extend_from_slice(&self.raw[cursor][0..self.size]);
    }

    let size = self.size as u32;
    GrayImage::from_vec(size, size, pixels).expect("Could not deserialize")
  }

  pub fn save(&self, path: impl AsRef<Path>) {
    let img: DynamicImage = self.get_gray_image().into();
    let img = img.fliph();

    let mut img: RgbImage = img.into();

    let halfway = self.size as f32 / 2.0;
    let clr = Rgb([255u8, 0, 0]);
    draw_line_segment_mut(&mut img, (0.0, halfway), (self.size as f32, halfway), clr);
    draw_line_segment_mut(&mut img, (halfway, 0.0), (halfway, self.size as f32), clr);

    img.save(path).unwrap();
  }
}

impl TryFrom<ImageRawRows> for GrayImage {
  type Error = PnpError;
  fn try_from(value: ImageRawRows) -> Result<Self, PnpError> {
    let vec = value.get_raw_vec();
    GrayImage::from_vec(value.size as u32, value.size as u32, vec).ok_or(PnpError::UnexpectedError(
      "Wrong image size to convert".to_string(),
    ))
  }
}
