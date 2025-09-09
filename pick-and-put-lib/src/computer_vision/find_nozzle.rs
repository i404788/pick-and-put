use imageproc::{
  contours::{find_contours, find_contours_with_threshold},
  drawing::draw_filled_circle_mut,
  geometry::min_area_rect,
  image::{DynamicImage, GrayImage, Rgba, imageops::colorops::contrast},
  point::Point,
  template_matching::find_extremes,
};

pub fn find_nozzle(image: impl Into<GrayImage>) -> Option<Point<f32>> {
  let image = contrast(&image.into(), 15.0);
  let contours = find_contours::<i32>(&image);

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
