mod offsets_db;
mod offsets_scan_cameras;
mod offsets_scan_nozzles;

pub use offsets_scan_cameras::*;
pub use offsets_scan_nozzles::*;

use super::Align;
use imageproc::point::Point;

pub fn get_aligned_xy(x: f64, y: f64, align: &Align) -> crate::Result<(f64, f64)> {
  use crate::database::singletons::{OffsetsToHead, SingletonModel};

  match align {
    Align::Center => Ok((x, y)),
    Align::CamLeft => {
      let offsets = OffsetsToHead::load();
      Ok((x + offsets.camera_left.x, y + offsets.camera_left.y))
    }
    Align::CamRight => {
      let offsets = OffsetsToHead::load();
      Ok((x + offsets.camera_right.x, y + offsets.camera_right.y))
    }
    Align::Nozzle(id) => {
      crate::ensure!(ARG, (1..=8).contains(id), "Nozzle ID must be 1-8");

      let offsets = OffsetsToHead::load();
      let offset = offsets.nozzles[*id as usize - 1];

      Ok((x + offset.x, y + offset.y))
    }
  }
}

pub(crate) fn convert_to_center_mm(
  src: Point<f64>,
  image_size: f64,
  side: crate::CameraSide,
) -> Point<f64> {
  let offset = image_size / 2.0;
  let src = Point::new(src.x - offset, src.y - offset);
  Point::new(crate::px_to_mm(src.x, side), crate::px_to_mm(src.y, side))
}
