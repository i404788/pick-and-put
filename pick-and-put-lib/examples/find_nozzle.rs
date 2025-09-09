use imageproc::{
  contours::find_contours_with_threshold,
  drawing::{draw_cross_mut, draw_filled_circle_mut, draw_polygon_mut},
  geometry::min_area_rect,
  image::{GrayImage, Rgba, open},
  template_matching::find_extremes,
};
use kicad_parser::common::Point;
use pick_and_put_lib::computer_vision::find_nozzle;

fn main() {
  let mut image = open("examples/4ee6092a-ce99-4cbc-b968-569d270e5c0a.webp").unwrap();

  let nozzle = find_nozzle(image.clone()).unwrap();

  draw_cross_mut(
    &mut image,
    Rgba([255, 0, 0, 255]),
    nozzle.x as i32,
    nozzle.y as i32,
  );

  image.save("./output.webp").unwrap();
  println!("Contours drawn and saved to output.webp");
}
