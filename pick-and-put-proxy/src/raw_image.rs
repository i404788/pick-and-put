use std::{
  fs,
  path::{Path, PathBuf},
  sync::OnceLock,
};

use imageproc::{
  drawing::draw_line_segment_mut,
  image::{DynamicImage, GrayImage, Rgb, RgbImage},
};
use pick_and_put_lib::{PnpError, common::WebpFile, messages::CapturedImage};

static PUBLIC_PATH: OnceLock<PathBuf> = OnceLock::new();

pub fn empty_tmp() {
  let mut path = PUBLIC_PATH.get().unwrap().clone();
  path.push("tmp");
  let _ = fs::remove_dir_all(path);
}

pub fn set_public_path(path: impl Into<PathBuf>) {
  let path = path.into();

  PUBLIC_PATH
    .set(path.clone())
    .expect("Public path can only be set once");

  println!("Set public path to: {}", path.display());
}

pub struct RawImageRows {
  pub size: usize,
  pub raw: Box<[[u8; 960]; 960]>,
}

impl RawImageRows {
  fn get_raw_vec(&self) -> Vec<u8> {
    let mut out = Vec::new();
    for cursor in 0..self.size {
      out.extend_from_slice(&self.raw[cursor][0..self.size]);
    }

    out
  }

  fn get_gray_image(&self) -> GrayImage {
    let mut pixels = Vec::new();
    for cursor in 0..self.size {
      pixels.extend_from_slice(&self.raw[cursor][0..self.size]);
    }

    let size = self.size as u32;
    GrayImage::from_vec(size, size, pixels).expect("Could not deserialize")
  }

  fn get_png_file(&self) -> Result<pick_and_put_lib::common::WebpFile, PnpError> {
    let mut bytes: Vec<u8> = Vec::new();
    let mut cursor = std::io::Cursor::new(&mut bytes);
    self
      .get_gray_image()
      .write_to(&mut cursor, imageproc::image::ImageFormat::WebP)
      .map_err(|e| PnpError::PngConversion(e.to_string()))?;

    Ok(pick_and_put_lib::common::WebpFile { bytes })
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

impl TryFrom<RawImageRows> for GrayImage {
  type Error = PnpError;
  fn try_from(value: RawImageRows) -> Result<Self, PnpError> {
    let vec = value.get_raw_vec();
    GrayImage::from_vec(value.size as u32, value.size as u32, vec).ok_or(PnpError::UnexpectedError(
      "Wrong image size to convert".to_string(),
    ))
  }
}

impl TryFrom<RawImageRows> for CapturedImage {
  type Error = PnpError;

  fn try_from(val: RawImageRows) -> Result<CapturedImage, PnpError> {
    Ok(CapturedImage {
      png: val.try_into()?,
    })
  }
}

impl TryFrom<RawImageRows> for WebpFile {
  type Error = PnpError;

  fn try_from(val: RawImageRows) -> Result<WebpFile, PnpError> {
    val.get_png_file()
  }
}
