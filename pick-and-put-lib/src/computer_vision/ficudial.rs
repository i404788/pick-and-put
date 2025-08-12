use imageproc::{
  contours::{BorderType, find_contours_with_threshold},
  point::Point,
  template_matching::find_extremes,
};

use crate::computer_vision::ImageWasm;

pub fn find_fiducial(image: &ImageWasm) -> Option<Point<f32>> {
  let gray_image = image.gray_image();
  let size = image.width() as f32;

  let threshold = find_extremes(&gray_image).max_value.saturating_sub(50);
  let contours = find_contours_with_threshold::<u32>(&gray_image, threshold);

  let mut tl_points = contours
    .iter()
    .filter_map(|contour| {
      if contour.border_type == BorderType::Hole {
        return None;
      }

      if contour.points.len() <= 20 {
        return None;
      }

      if contour.parent.is_some() {
        return None;
      }

      let tl_center = contour
        .points
        .iter()
        .fold((0.0, 0.0), |(sum_x, sum_y), point| {
          (sum_x + point.x as f32, sum_y + point.y as f32)
        });

      // Center of the contour / shape.
      Some(Point::new(
        tl_center.0 / contour.points.len() as f32,
        tl_center.1 / contour.points.len() as f32,
      ))
    })
    .collect::<Vec<_>>();

  tl_points.sort_by(|a, b| {
    let offset = size / 2.0;
    let dist_a = (a.x - offset).abs() + (a.y - offset).abs();
    let dist_b = (b.x - offset).abs() + (b.y - offset).abs();
    dist_a.total_cmp(&dist_b)
  });

  tl_points.first().cloned()
}
