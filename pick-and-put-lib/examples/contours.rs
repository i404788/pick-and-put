use imageproc::{
  contours::find_contours_with_threshold,
  drawing::{draw_filled_circle_mut, draw_polygon_mut},
  geometry::min_area_rect,
  image::{Rgba, open},
  template_matching::find_extremes,
};

fn main() {
  let mut image = open("./examples/contours.webp").unwrap();

  let gray = image.clone().into_luma8();
  let extremes = find_extremes(&gray);
  let contours = find_contours_with_threshold::<i32>(&gray, extremes.max_value - 50);

  let all_points = contours
    .iter()
    .flat_map(|c| c.points.clone().into_iter())
    .collect::<Vec<_>>();

  let polygon = min_area_rect(&all_points);
  draw_polygon_mut(&mut image, &polygon, Rgba([255, 0, 0, 255]));

  let mut cursor: u32 = 0;
  for contour in contours {
    cursor += 1;
    let color = Rgba([
      cursor as u8,
      (cursor * 10 % 255) as u8,
      (cursor * 50 % 255) as u8,
      255,
    ]);
    println!("Contour {}: {} points", cursor, contour.points.len());
    for point in contour.points {
      draw_filled_circle_mut(&mut image, (point.x, point.y), 1, color);
    }
  }

  image.save("./output.webp").unwrap();
  println!("Contours drawn and saved to output.webp");
}
