mod fiducial_zero;
pub use fiducial_zero::*;

/// The coordinates from the center of the image.
/// This has been translated from pixel -> movement
///
/// x0 y0 is exactly in the middle of the image.
#[derive(Debug)]
pub struct ImagePos {
  pub x: f32,
  pub y: f32,
}

impl ImagePos {
  pub fn topleft(pixel_x: f32, pixel_y: f32, size: f32) -> Self {
    Self {
      x: (pixel_x - size / 2.0) * -0.02,
      y: (pixel_y - size / 2.0) * 0.02,
    }
  }
}
