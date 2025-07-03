use std::fs;

use imageproc::contours::{self, BorderType, Contour};
use imageproc::drawing::{draw_cross_mut, draw_line_segment_mut};
use imageproc::image::{GrayImage, Luma, Pixel, Rgb, Rgba};
use pick_and_put_lib::TagFilteredWs;
use pick_and_put_lib::messages::{AnyMessage, CapturedImage};
use pick_and_put_lib::requests::{CameraCapture, CameraSide, MoveTo, Nozzle};

use imageproc::definitions::{HasBlack, HasWhite};
use pick_and_put_proxy::vision::find_fiducial_zero;

const URI: &str = env!("WEBSOCKET_URI");

#[tokio::main]
pub async fn main() {
  let img = imageproc::utils::load_image_or_panic("./pics/init-pos.png");
  let result = find_fiducial_zero(img.into()).unwrap();

  dbg!(result);

  // img.save("out.png").unwrap();
}
