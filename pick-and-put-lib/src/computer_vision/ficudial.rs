use imageproc::{
  contours::{BorderType, find_contours_with_threshold},
  geometry::min_area_rect,
  point::Point,
  template_matching::find_extremes,
};

use crate::computer_vision::ImageWasm;

pub fn find_fiducial(image: &ImageWasm) -> Option<Point<f32>> {
  let gray_image = image.gray_image();
  let size = image.width() as f32;

  let threshold = find_extremes(&gray_image).max_value.saturating_sub(50);
  let contours = find_contours_with_threshold::<i32>(&gray_image, threshold);

  use imageproc::image::{DynamicImage, Rgba, RgbaImage};
  let canvas: DynamicImage = image.0.clone().into();
  let mut canvas: RgbaImage = canvas.into_rgba8();
  let mut color_offset = 0;

  let mut tl_points = contours
    .iter()
    .filter_map(|contour| {
      if contour.border_type == BorderType::Hole {
        return None;
      }

      if contour.points.len() <= 25 {
        return None;
      }

      let [topleft, topright, bottomright, bottomleft] = min_area_rect(&contour.points);

      imageproc::drawing::draw_hollow_polygon_mut(
        &mut canvas,
        &[topleft, topright, bottomright, bottomleft]
          .iter()
          .map(|p| Point::new(p.x as f32, p.y as f32))
          .collect::<Vec<_>>(),
        Rgba([255, 0, 0, 255]),
      );

      let width = topright.x - topleft.x;
      let height = bottomleft.y - topleft.y;
      if width < 20 || height < 20 {
        return None; // Skip small rectangles
      }

      let tl_center = [topleft, topright, bottomright, bottomleft]
        .iter()
        .fold((0.0, 0.0), |(sum_x, sum_y), point| {
          (sum_x + point.x as f32, sum_y + point.y as f32)
        });

      // Center of the contour / shape.
      Some(Point::new(tl_center.0 / 4.0, tl_center.1 / 4.0))
    })
    .collect::<Vec<_>>();

  for point in &tl_points {
    let color = Rgba([255, 255u8.saturating_sub(color_offset), 0, 255]);
    color_offset = color_offset.wrapping_add(10);

    imageproc::drawing::draw_filled_circle_mut(
      &mut canvas,
      (point.x as i32, point.y as i32),
      5,
      color,
    );
  }

  canvas.save("./fff.png").unwrap();

  tl_points.sort_by(|a, b| {
    let offset = size / 2.0;
    let dist_a = (a.x - offset).abs() + (a.y - offset).abs();
    let dist_b = (b.x - offset).abs() + (b.y - offset).abs();
    dist_a.total_cmp(&dist_b)
  });

  tl_points.first().cloned()
}
