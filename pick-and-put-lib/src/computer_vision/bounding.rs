use imageproc::contours::{Contour, find_contours_with_threshold};
use imageproc::geometry::approximate_polygon_dp;
use imageproc::point::Point;
#[cfg(feature = "wasm")]
use wasm_bindgen::prelude::wasm_bindgen;

use crate::{console_error, console_log};

use super::image::GrayImageWasm;

#[derive(Copy, Clone, Debug, PartialEq)]
#[cfg_attr(feature = "wasm", wasm_bindgen(inspectable))]
pub struct AngledRect {
  #[cfg_attr(feature = "wasm", wasm_bindgen(skip))]
  pub top_left: Point<f32>,
  #[cfg_attr(feature = "wasm", wasm_bindgen(skip))]
  pub top_right: Point<f32>,
  #[cfg_attr(feature = "wasm", wasm_bindgen(skip))]
  pub bottom_right: Point<f32>,
  #[cfg_attr(feature = "wasm", wasm_bindgen(skip))]
  pub bottom_left: Point<f32>,
}

impl AngledRect {
  pub fn polygon(&self) -> [Point<f32>; 4] {
    [
      self.top_left,
      self.top_right,
      self.bottom_right,
      self.bottom_left,
    ]
  }

  pub fn center(&self) -> Point<f32> {
    Point::new(
      (self.top_left.x + self.top_right.x + self.bottom_right.x + self.bottom_left.x) / 4.0,
      (self.top_left.y + self.top_right.y + self.bottom_right.y + self.bottom_left.y) / 4.0,
    )
  }

  pub fn angle(&self) -> f32 {
    let dx = self.top_right.x - self.top_left.x;
    let dy = self.top_right.y - self.top_left.y;
    dy.atan2(dx)
  }

  pub fn width(&self) -> f32 {
    let dx = self.top_right.x - self.top_left.x;
    let dy = self.top_right.y - self.top_left.y;
    (dx * dx + dy * dy).sqrt()
  }

  pub fn height(&self) -> f32 {
    let dx = self.bottom_left.x - self.top_left.x;
    let dy = self.bottom_left.y - self.top_left.y;
    (dx * dx + dy * dy).sqrt()
  }
}

fn order_rectangle_points(mut points: Vec<Point<i32>>) -> Option<AngledRect> {
  if points.len() != 4 {
    return None;
  }

  // Find centroid
  let cx = points.iter().map(|p| p.x as f32).sum::<f32>() / 4.0;
  let cy = points.iter().map(|p| p.y as f32).sum::<f32>() / 4.0;
  let centroid = Point::new(cx, cy);

  // Sort points by angle from centroid (clockwise from top)
  points.sort_by(|a, b| {
    let angle_a = (a.y as f32 - cy).atan2(a.x as f32 - cx);
    let angle_b = (b.y as f32 - cy).atan2(b.x as f32 - cx);
    angle_a.partial_cmp(&angle_b).unwrap()
  });

  // Find the topmost point (smallest y) as starting reference
  let top_idx = points
    .iter()
    .enumerate()
    .min_by_key(|(_, p)| p.y)
    .map(|(i, _)| i)?;

  // Reorder starting from the topmost point
  let mut ordered = Vec::new();
  for i in 0..4 {
    ordered.push(points[(top_idx + i) % 4]);
  }

  Some(AngledRect {
    top_left: Point::new(ordered[0].x as f32, ordered[0].y as f32),
    top_right: Point::new(ordered[1].x as f32, ordered[1].y as f32),
    bottom_right: Point::new(ordered[2].x as f32, ordered[2].y as f32),
    bottom_left: Point::new(ordered[3].x as f32, ordered[3].y as f32),
  })
}

#[cfg_attr(feature = "wasm", wasm_bindgen(js_name = "findBoundingRect"))]
pub fn find_bounding_rect(image: &GrayImageWasm) -> Option<AngledRect> {
  // Find contours at a threshold (e.g., 128)
  let contours = find_contours_with_threshold::<i32>(&image.into(), 128);

  // Find the largest contour (assuming the chip is the largest object)
  let Contour { points, .. } = contours.into_iter().max_by_key(|c| c.points.len())?;

  if points.len() < 4 {
    console_log!("Not enough points in contour: {}", points.len());
    return None;
  }

  // Try different epsilon values to get exactly 4 points
  let mut epsilon = 2.0;
  let mut simplified = approximate_polygon_dp(&points, epsilon, true);

  // Increase epsilon until we get exactly 4 points or reach a reasonable limit
  while simplified.len() != 4 && epsilon <= 50.0 {
    epsilon += 0.5;
    simplified = approximate_polygon_dp(&points, epsilon, true);
  }

  if simplified.len() != 4 {
    console_error!(
      "Could not simplify to 4 points. Got {} points with epsilon {}",
      simplified.len(),
      epsilon
    );
    return None;
  }

  console_log!(
    "Simplified to 4 points with epsilon {}: {:?}",
    epsilon,
    simplified
  );

  // Order the points to form a proper rectangle
  let angled_rect = order_rectangle_points(simplified)?;

  console_log!(
    "Angled Rectangle:\n  top_left: {:?}\n  top_right: {:?}\n  bottom_right: {:?}\n  bottom_left: {:?}\n  angle: {:.2}°\n  width: {:.2}\n  height: {:.2}",
    angled_rect.top_left,
    angled_rect.top_right,
    angled_rect.bottom_right,
    angled_rect.bottom_left,
    angled_rect.angle().to_degrees(),
    angled_rect.width(),
    angled_rect.height()
  );

  Some(angled_rect)
}
