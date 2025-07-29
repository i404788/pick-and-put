use imageproc::image::{self, DynamicImage, GrayImage};
#[cfg(feature = "wasm")]
use wasm_bindgen::prelude::wasm_bindgen;

#[cfg_attr(feature = "wasm", wasm_bindgen)]
pub struct GrayImageWasm(#[cfg_attr(feature = "wasm", wasm_bindgen(skip))] pub GrayImage);

#[cfg_attr(feature = "wasm", wasm_bindgen)]
impl GrayImageWasm {
  #[cfg_attr(feature = "wasm", wasm_bindgen(constructor))]
  pub fn new(mut webp_data: Vec<u8>) -> Self {
    let mut input = std::io::Cursor::new(&mut webp_data);

    let decoder = image::codecs::webp::WebPDecoder::new(&mut input).unwrap();
    let image = DynamicImage::from_decoder(decoder).unwrap();

    Self(image.to_luma8())
  }
}
