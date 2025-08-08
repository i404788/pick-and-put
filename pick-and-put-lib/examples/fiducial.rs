use imageproc::{
  contours::find_contours_with_threshold,
  definitions::HasWhite,
  drawing::draw_cross_mut,
  image::{Rgba, open},
  point::Point,
  template_matching::find_extremes,
};

fn main() {
  let mut image = open("./examples/fiducial.webp").unwrap();

  let gray = image.clone().into_luma8();
  let size = gray.width() as f32;

  let threshold = find_extremes(&gray).max_value.saturating_sub(50);
  let contours = find_contours_with_threshold::<u32>(&image.to_luma8(), threshold);

  let mut tl_points = contours
    .iter()
    .filter_map(|contour| {
      if contour.parent.is_none() {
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
      } else {
        None
      }
    })
    .collect::<Vec<_>>();

  tl_points.sort_by(|a, b| {
    let offset = size / 2.0;
    let dist_a = (a.x - offset).abs() + (a.y - offset).abs();
    let dist_b = (b.x - offset).abs() + (b.y - offset).abs();
    dist_a.total_cmp(&dist_b)
  });

  for center in &tl_points {
    println!("Found: ({}, {})", center.x, center.y);
    draw_cross_mut(
      &mut image,
      Rgba([255, 0, 0, 255]),
      center.x as i32,
      center.y as i32,
    );
  }
  if let Some(center) = tl_points.first() {
    println!("Center fiducial: ({}, {})", center.x, center.y);
    draw_cross_mut(
      &mut image,
      Rgba([0, 0, 255, 255]),
      center.x as i32,
      center.y as i32,
    );
  }

  image.save("./output_fiducial.png").unwrap();
}
