use imageproc::point::Point;
use imageproc::template_matching::find_extremes;
use imageproc::{contours::find_contours_with_threshold, geometry::min_area_rect};
#[cfg(feature = "wasm")]
use wasm_bindgen::prelude::wasm_bindgen;

use super::image::ImageWasm;

#[derive(Copy, Clone, Debug, PartialEq)]
#[cfg_attr(feature = "wasm", wasm_bindgen(inspectable))]
pub struct AngledRect([Point<f32>; 4]);

impl AngledRect {
  pub fn identity() -> Self {
    AngledRect([
      Point { x: 0.0, y: 0.0 },
      Point { x: 1.0, y: 0.0 },
      Point { x: 1.0, y: 1.0 },
      Point { x: 0.0, y: 1.0 },
    ])
  }

  pub fn nonzero_size(&self) -> bool {
    self.width() > 0. && self.height() > 0.
  }

  pub fn from_points(points: [Point<i32>; 4]) -> Self {
    AngledRect(points.map(|p| Point {
      x: p.x as f32,
      y: p.y as f32,
    }))
  }

  pub fn polygon(&self) -> [Point<f32>; 4] {
    [self.0[0], self.0[1], self.0[2], self.0[3]]
  }

  pub fn center(&self) -> Point<f32> {
    let x = self.0.iter().map(|p| p.x).sum::<f32>() / 4.0;
    let y = self.0.iter().map(|p| p.y).sum::<f32>() / 4.0;
    Point { x, y }
  }

  pub fn add_offset_to(&self, point: nalgebra::Point2<f32>) -> nalgebra::Point2<f32> {
    let center = self.center();
    nalgebra::Point2::new(point.x + center.x, point.y + center.y)
  }
}

#[cfg_attr(feature = "wasm", wasm_bindgen)]
impl AngledRect {
  /// The rotation of the rectangle in degrees.
  #[cfg_attr(feature = "wasm", wasm_bindgen(getter))]
  pub fn rotation(&self) -> f32 {
    let dx = self.0[1].x - self.0[0].x;
    let dy = self.0[1].y - self.0[0].y;
    dy.atan2(dx).to_degrees()
  }

  #[cfg_attr(feature = "wasm", wasm_bindgen(getter))]
  pub fn width(&self) -> f32 {
    let dx = self.0[1].x - self.0[0].x;
    let dy = self.0[1].y - self.0[0].y;
    (dx * dx + dy * dy).sqrt()
  }

  #[cfg_attr(feature = "wasm", wasm_bindgen(getter))]
  pub fn height(&self) -> f32 {
    let dx = self.0[3].x - self.0[0].x;
    let dy = self.0[3].y - self.0[0].y;
    (dx * dx + dy * dy).sqrt()
  }

  #[cfg_attr(feature = "wasm", wasm_bindgen(getter, js_name = "center"))]
  pub fn center_js(&self) -> Vec<f32> {
    let x = (self.0[0].x + self.0[2].x) / 2.0;
    let y = (self.0[0].y + self.0[2].y) / 2.0;
    vec![x, y]
  }
}

#[cfg_attr(feature = "wasm", wasm_bindgen(js_name = "findBoundingRect"))]
pub fn find_bounding_rect(image: &ImageWasm) -> Option<AngledRect> {
  let grayimage = image.gray_image();
  let threshold = find_extremes(&grayimage).max_value.saturating_sub(50);
  if threshold == 0 {
    return None;
  }

  let contours = find_contours_with_threshold::<i32>(&grayimage, threshold);

  let all_points = contours
    .into_iter()
    .flat_map(|c| c.points.into_iter())
    .collect::<Vec<_>>();

  let polygon = min_area_rect(&all_points);

  Some(AngledRect::from_points(polygon))
}
