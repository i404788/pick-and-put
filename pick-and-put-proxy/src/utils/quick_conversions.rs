use imageproc::point::Point;

pub trait QuickConversions {
  fn into_center_xy(self, image_size: f32) -> Self;
  fn into_to_mm(self, side: crate::CameraSide) -> Self;
}

impl QuickConversions for Point<f32> {
  fn into_center_xy(self, image_size: f32) -> Self {
    let offset = image_size / 2.0;
    Point::new(self.x - offset, self.y - offset)
  }

  fn into_to_mm(self, side: crate::CameraSide) -> Self {
    Point::new(crate::px_to_mm(self.x, side), crate::px_to_mm(self.y, side))
  }
}
