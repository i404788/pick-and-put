use std::sync::LazyLock;

use image::{DynamicImage, Rgba};
use imageproc::drawing::draw_text_mut;

use ab_glyph::{Font, FontRef};

static FONT: LazyLock<FontRef> = LazyLock::new(|| {
  FontRef::try_from_slice(include_bytes!("DejaVuSans.ttf")).expect("Failed to load font")
});

pub fn draw_text(image: &mut DynamicImage, mark: &str) {
  let scale = FONT.pt_to_px_scale(24.0).unwrap();

  draw_text_mut(
    image,
    Rgba([0u8, 255u8, 0, 255]),
    32,
    32,
    scale,
    &*FONT,
    mark,
  )
}
