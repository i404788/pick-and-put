use imageproc::image::{self, DynamicImage, GrayImage, RgbImage};

#[cfg(feature = "wasm")]
use wasm_bindgen::prelude::wasm_bindgen;

use crate::computer_vision::bounding::AngledRect;

#[cfg_attr(feature = "wasm", wasm_bindgen)]
pub struct ImageWasm(#[cfg_attr(feature = "wasm", wasm_bindgen(skip))] pub RgbImage);

#[cfg_attr(feature = "wasm", wasm_bindgen)]
impl ImageWasm {
  #[cfg_attr(feature = "wasm", wasm_bindgen(js_name = "fromWebp"))]
  pub fn from_webp(mut webp_data: Vec<u8>) -> Self {
    let mut input = std::io::Cursor::new(&mut webp_data);

    let decoder = image::codecs::webp::WebPDecoder::new(&mut input).unwrap();
    let image = DynamicImage::from_decoder(decoder).unwrap();

    Self(image.to_rgb8())
  }

  #[cfg_attr(feature = "wasm", wasm_bindgen(js_name = "drawAngledRect"))]
  pub fn draw_angled_rect(&mut self, rect: &AngledRect) {
    use imageproc::drawing::draw_hollow_polygon_mut;

    // Draw a hollow rectangle on the image
    draw_hollow_polygon_mut(&mut self.0, &rect.polygon_f32(), image::Rgb([255, 0, 0]));
  }

  #[cfg_attr(feature = "wasm", wasm_bindgen(js_name = "toWebp"))]
  pub fn to_webp(&self) -> Result<Vec<u8>, String> {
    let mut output = Vec::new();
    let encoder = image::codecs::webp::WebPEncoder::new_lossless(&mut output);
    self
      .0
      .write_with_encoder(encoder)
      .map_err(|e| format!("Failed to encode to WebP: {e}"))?;

    Ok(output)
  }
}

impl ImageWasm {
  pub fn width(&self) -> u32 {
    self.0.width()
  }

  pub fn height(&self) -> u32 {
    self.0.height()
  }

  pub fn gray_image(&self) -> GrayImage {
    let dynamic: DynamicImage = self.0.clone().into();
    dynamic.to_luma8()
  }
}

impl From<DynamicImage> for ImageWasm {
  fn from(image: DynamicImage) -> Self {
    ImageWasm(image.to_rgb8())
  }
}

impl From<GrayImage> for ImageWasm {
  fn from(image: GrayImage) -> Self {
    let dynamic: DynamicImage = image.into();
    ImageWasm(dynamic.to_rgb8())
  }
}
