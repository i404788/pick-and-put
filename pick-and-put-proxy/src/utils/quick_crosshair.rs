use image::{DynamicImage, Rgba};

pub fn quick_crosshair(image: impl Into<DynamicImage>) -> DynamicImage {
  let image = image.into().into_rgba8();
  let (width, height) = image.dimensions();
  let mut output = image.clone();

  // Draw crosshair
  for x in 0..width {
    output.put_pixel(x, height / 2, Rgba([255, 0, 0, 255]));
  }
  for y in 0..height {
    output.put_pixel(width / 2, y, Rgba([255, 0, 0, 255]));
  }

  output.into()
}
