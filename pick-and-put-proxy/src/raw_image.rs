use std::path::Path;

use imageproc::{
  definitions::HasBlack,
  drawing::draw_line_segment_mut,
  image::{DynamicImage, GrayImage, Luma, Rgb, RgbImage, Rgba},
};
use pick_and_put_lib::{PnpError, messages::CapturedImage};

pub struct RawImage {
  pub size: usize,
  pub raw: Vec<u8>,
}

impl RawImage {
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

    writer.write_image_data(&self.raw).unwrap(); // Save
    drop(writer);

    output
  }

  pub fn save(&self, path: impl AsRef<Path>) {
    let img: DynamicImage =
      GrayImage::from_vec(self.size as u32, self.size as u32, self.raw.to_vec())
        .unwrap()
        .into();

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
    GrayImage::from_vec(value.size as u32, value.size as u32, value.raw).ok_or(
      PnpError::UnexpectedError("Wrong image size to convert".to_string()),
    )
  }
}

impl From<RawImage> for CapturedImage {
  fn from(val: RawImage) -> Self {
    CapturedImage {
      width: val.size as u32,
      height: val.size as u32,
      png: val.get_png(),
    }
  }
}
