use imageproc::{
  contours::find_contours,
  geometry::min_area_rect,
  image::{GrayImage, imageops::colorops::contrast},
  point::Point,
};

pub fn find_nozzle(image: impl Into<GrayImage>) -> Option<Point<f64>> {
  let image = contrast(&image.into(), 15.0);
  let contours = find_contours::<i32>(&image);

  let centers = contours
    .iter()
    .filter(|c| c.points.len() > 50)
    .filter(|c| c.border_type == imageproc::contours::BorderType::Hole)
    .map(|c| {
      let polygon = min_area_rect(&c.points);
      let x = polygon.iter().fold(0.0, |x, p| x + p.x as f64) / polygon.len() as f64;
      let y = polygon.iter().fold(0.0, |y, p| y + p.y as f64) / polygon.len() as f64;
      Point { x, y }
    })
    .collect::<Vec<_>>();

  super::find_most_center(&centers, image.width() as f64).cloned()
}
