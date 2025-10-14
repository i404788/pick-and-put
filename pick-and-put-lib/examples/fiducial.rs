use imageproc::{
  contours::find_contours_with_threshold,
  definitions::HasWhite,
  drawing::{draw_cross_mut, draw_hollow_circle, draw_hollow_circle_mut},
  geometry::min_area_rect,
  image::{self, DynamicImage, Rgba, open},
  point::Point,
  template_matching::find_extremes,
};

fn main() {
  let mut image = open("./camera_1.png").unwrap().into_luma8();
  let mut gray = image.clone();
  let size = gray.width() as f32;
  let fiducial = open("./camcap-fiducial.png").unwrap();

  let point = pick_and_put_lib::computer_vision::find_fiducial_inverted(gray.clone());

  if let Some(point) = point {
    println!("Found fiducial at: ({}, {})", point.x, point.y);
    draw_hollow_circle(
      &DynamicImage::from(image),
      (point.x as i32, point.y as i32),
      5,
      Rgba([255, 0, 0, 255]),
    )
    .save("./output_fiducial.png")
    .unwrap();
  } else {
    println!("No fiducial found");
  }

  // for center in &tl_points {
  //   println!("Found: ({}, {})", center.x, center.y);
  //   draw_cross_mut(
  //     &mut image,
  //     Rgba([255, 0, 0, 255]),
  //     center.x as i32,
  //     center.y as i32,
  //   );
  // }
  // if let Some(center) = tl_points.first() {
  //   println!("Center fiducial: ({}, {})", center.x, center.y);
  //   draw_cross_mut(
  //     &mut image,
  //     Rgba([0, 0, 255, 255]),
  //     center.x as i32,
  //     center.y as i32,
  //   );
  // }
}
