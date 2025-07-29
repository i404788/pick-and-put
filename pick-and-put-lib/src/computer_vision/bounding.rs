use imageproc::contours::{Contour, find_contours_with_threshold};
use imageproc::geometry::approximate_polygon_dp;

#[cfg(feature = "wasm")]
use wasm_bindgen::prelude::wasm_bindgen;

use crate::computer_vision::image::GrayImageWasm;

#[cfg_attr(feature = "wasm", wasm_bindgen)]
pub fn find_bounding(image: GrayImageWasm) -> Vec<i32> {
  // Find contours at a threshold (e.g., 128)
  let contours = find_contours_with_threshold::<i32>(&image.0, 128);

  // Find the largest contour (assuming the chip is the largest object)
  let largest = contours.into_iter().max_by_key(|c| c.points.len());

  if let Some(Contour { points, .. }) = largest {
    // `convex_hull` to find the outer hull of all the points.
    // let points = convex_hull(points);

    let simplified = approximate_polygon_dp(&points, 1.0, true);

    // Compute the bounding rectangle
    let min_x = simplified.iter().map(|p| p.x).min().unwrap();
    let max_x = simplified.iter().map(|p| p.x).max().unwrap();
    let min_y = simplified.iter().map(|p| p.y).min().unwrap();
    let max_y = points.iter().map(|p| p.y).max().unwrap();

    vec![min_x, max_x, min_y, max_y]
  } else {
    println!("No contour found");

    vec![]
  }
}

// `approximate_polygon_dp` to simplify
