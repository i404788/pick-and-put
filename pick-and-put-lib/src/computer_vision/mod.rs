mod bounding;
mod find_fiducial;
mod find_image;
mod find_nozzle;
mod image;

pub use bounding::*;
pub use find_fiducial::*;
pub use find_image::*;
pub use find_nozzle::*;
pub use image::*;

use imageproc::point::Point;

pub(crate) fn find_most_center(points: &[Point<f64>], size: f64) -> Option<&Point<f64>> {
  if points.len() < 2 {
    return points.first();
  }

  let offset = size / 2.0;
  let mut b = &points[0];
  for a in &points[1..] {
    let dist_a = (a.x - offset).abs() + (a.y - offset).abs();
    let dist_b = (b.x - offset).abs() + (b.y - offset).abs();
    if dist_a < dist_b {
      b = a;
    }
  }

  Some(b)
}
