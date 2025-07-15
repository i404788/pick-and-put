use std::{
  fs,
  path::{Path, PathBuf},
  sync::OnceLock,
};

use imageproc::{
  drawing::{draw_line_segment_mut, draw_text_mut},
  image::{DynamicImage, GrayImage, Rgb, RgbImage},
};
use pick_and_put_lib::{PnpError, common::PngFile, messages::CapturedImage};

static PUBLIC_PATH: OnceLock<PathBuf> = OnceLock::new();

pub fn empty_tmp() {
  let mut path = PUBLIC_PATH.get().unwrap().clone();
  path.push("tmp");
  fs::remove_dir_all(path);
}

pub fn set_public_path(path: impl Into<PathBuf>) {
  let path = path.into();

  PUBLIC_PATH
    .set(path.clone())
    .expect("Public path can only be set once");

  println!("Set public path to: {}", path.display());
}

pub struct RawImage {
  pub size: usize,
  pub raw: Box<[[u8; 960]; 960]>,
}

impl RawImage {
  fn get_raw_vec(&self) -> Vec<u8> {
    let mut out = Vec::new();
    for cursor in 0..self.size {
      out.extend_from_slice(&self.raw[cursor][0..self.size]);
    }

    out
  }

  fn get_png(&self) -> Vec<u8> {
    let mut output = Vec::new();

    let mut encoder = png::Encoder::new(&mut output, self.size as u32, self.size as u32); // Width is 2 pixels and height is 1.
    encoder.set_color(png::ColorType::Grayscale);
    encoder.set_depth(png::BitDepth::Eight);
    // encoder.set_source_gamma(png::ScaledFloat::from_scaled(45455)); // 1.0 / 2.2, scaled by 100000
    // encoder.set_source_gamma(png::ScaledFloat::new(1.0 / 2.2)); // 1.0 / 2.2, unscaled, but rounded

    // let source_chromaticities = png::SourceChromaticities::new(
    //   // Using unscaled instantiation here
    //   (0.31270, 0.32900),
    //   (0.64000, 0.33000),
    //   (0.30000, 0.60000),
    //   (0.15000, 0.06000),
    // );

    // encoder.set_source_chromaticities(source_chromaticities);
    let mut writer = encoder.write_header().unwrap();

    let raw = self.get_raw_vec();
    writer.write_image_data(&raw).unwrap(); // Save
    drop(writer);

    output
  }

  pub fn save(&self, path: impl AsRef<Path>) {
    let raw = self.get_raw_vec();
    let img: DynamicImage = GrayImage::from_vec(self.size as u32, self.size as u32, raw)
      .unwrap()
      .into();
    let img = img.fliph();

    let mut img: RgbImage = img.into();

    let halfway = self.size as f32 / 2.0;
    let clr = Rgb([255u8, 0, 0]);
    draw_line_segment_mut(&mut img, (0.0, halfway), (self.size as f32, halfway), clr);
    draw_line_segment_mut(&mut img, (halfway, 0.0), (halfway, self.size as f32), clr);

    img.save(path).unwrap();
  }
}

impl TryFrom<RawImage> for GrayImage {
  type Error = PnpError;
  fn try_from(value: RawImage) -> Result<Self, PnpError> {
    let vec = value.get_raw_vec();
    GrayImage::from_vec(value.size as u32, value.size as u32, vec).ok_or(PnpError::UnexpectedError(
      "Wrong image size to convert".to_string(),
    ))
  }
}

impl TryFrom<RawImage> for CapturedImage {
  type Error = PnpError;

  fn try_from(val: RawImage) -> Result<CapturedImage, PnpError> {
    Ok(CapturedImage {
      png: val.try_into()?,
    })
  }
}

impl TryFrom<RawImage> for PngFile {
  type Error = PnpError;

  fn try_from(val: RawImage) -> Result<PngFile, PnpError> {
    let png = val.get_png();
    let id = uuid::Uuid::new_v4().to_string();

    let mut path = PUBLIC_PATH.get().unwrap().clone();
    path.push(&id);
    path.push("tmp");
    fs::create_dir_all(&path);

    path.set_extension("png");

    fs::write(&path, png).map_err(|e| PnpError::PngConversion(e.to_string()))?;

    Ok(Self {
      id,
      absolute_path: path.to_string_lossy().into(),
    })
  }
}
