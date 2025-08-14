use imageproc::{
  contours::find_contours_with_threshold,
  definitions::HasWhite,
  drawing::{draw_cross_mut, draw_hollow_circle_mut},
  geometry::min_area_rect,
  image::{Rgba, open},
  point::Point,
  template_matching::find_extremes,
};

fn main() {
  let mut image = open("./examples/fiducial.webp").unwrap();

  let gray = image.clone().into_luma8();
  let size = gray.width() as f32;

  let point = pick_and_put_lib::computer_vision::find_fiducial(&gray.clone().into());

  if let Some(point) = point {
    println!("Found fiducial at: ({}, {})", point.x, point.y);
    draw_hollow_circle_mut(
      &mut image,
      (point.x as i32, point.y as i32),
      5,
      Rgba([255, 0, 0, 255]),
    );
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

  image.save("./output_fiducial.png").unwrap();
}
