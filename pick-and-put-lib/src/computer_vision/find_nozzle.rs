use imageproc::{
  contours::find_contours_with_threshold, geometry::min_area_rect, image::GrayImage, point::Point,
  template_matching::find_extremes,
};

pub fn find_nozzle(image: impl Into<GrayImage>) -> Option<Point<f32>> {
  let image = image.into();
  let extremes = find_extremes(&image);
  let contours = find_contours_with_threshold::<i32>(&image, extremes.max_value - 100);

  let centers = contours
    .iter()
    .filter(|c| c.points.len() > 50)
    .filter(|c| c.border_type == imageproc::contours::BorderType::Hole)
    .map(|c| {
      let polygon = min_area_rect(&c.points);
      let x = polygon.iter().fold(0.0, |x, p| x + p.x as f32) / polygon.len() as f32;
      let y = polygon.iter().fold(0.0, |y, p| y + p.y as f32) / polygon.len() as f32;
      Point { x, y }
    })
    .collect::<Vec<_>>();

  super::find_most_center(&centers, image.width() as f32).cloned()
}
