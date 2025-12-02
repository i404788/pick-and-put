use imageproc::{
  contours::{BorderType, find_contours_with_threshold},
  geometry::min_area_rect,
  image::{self, DynamicImage, GrayImage, RgbImage},
  point::Point,
  template_matching::find_extremes,
};

pub fn find_fiducial(image: impl Into<GrayImage>) -> Option<Point<f64>> {
  let gray_image = image.into();

  let threshold = find_extremes(&gray_image).max_value.saturating_sub(50);
  let contours = find_contours_with_threshold::<i32>(&gray_image, threshold);

  let tl_points = contours
    .iter()
    .filter_map(|contour| {
      if contour.border_type == BorderType::Hole {
        return None;
      }

      if contour.points.len() <= 25 {
        return None;
      }

      let [topleft, topright, bottomright, bottomleft] = min_area_rect(&contour.points);

      let width = topright.x - topleft.x;
      let height = bottomleft.y - topleft.y;
      if width < 20 || height < 20 {
        return None; // Skip small rectangles
      }

      if contour.points.len() > (((width + height) * 5) / 2) as usize {
        // Unlikely to be a fiducial if countour has high surface area
        // TODO: tune until onnx model is done
        return None;
      }

      let tl_center = [topleft, topright, bottomright, bottomleft]
        .iter()
        .fold((0.0, 0.0), |(sum_x, sum_y), point| {
          (sum_x + point.x as f64, sum_y + point.y as f64)
        });

      // Center of the contour / shape.
      Some(Point::new(tl_center.0 / 4.0, tl_center.1 / 4.0))
    })
    .collect::<Vec<_>>();

  super::find_most_center(&tl_points, gray_image.width() as f64).cloned()
}

pub fn find_fiducial_inverted(image: impl Into<GrayImage>) -> Option<Point<f64>> {
  let gray_image = image.into();
  let mut out: RgbImage = DynamicImage::from(gray_image.clone()).into_rgb8();
  let threshold = find_extremes(&gray_image).max_value.saturating_sub(50);
  let contours = find_contours_with_threshold::<i32>(&gray_image, threshold);

  let tl_points = contours
    .iter()
    .filter_map(|contour| {
      for p in contour.points.iter() {
        imageproc::drawing::draw_cross_mut(&mut out, image::Rgb([255, 0, 0]), p.x, p.y);
      }
      if contour.border_type != BorderType::Hole {
        return None;
      }

      if contour.points.len() <= 25 {
        return None;
      }

      let [topleft, topright, bottomright, bottomleft] = min_area_rect(&contour.points);

      let width = topright.x - topleft.x;
      let height = bottomleft.y - topleft.y;
      if width < 20 || height < 20 {
        return None; // Skip small rectangles
      }

      let tl_center = [topleft, topright, bottomright, bottomleft]
        .iter()
        .fold((0.0, 0.0), |(sum_x, sum_y), point| {
          (sum_x + point.x as f64, sum_y + point.y as f64)
        });

      // Center of the contour / shape.
      Some(Point::new(tl_center.0 / 4.0, tl_center.1 / 4.0))
    })
    .collect::<Vec<_>>();
  out.save("stuff.png").unwrap();
  super::find_most_center(&tl_points, gray_image.width() as f64).cloned()
}
