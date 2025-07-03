use std::fs;

use imageproc::contours::{self, BorderType, Contour};
use imageproc::drawing::{draw_cross_mut, draw_line_segment_mut};
use imageproc::image::{GrayImage, Luma, Pixel, Rgb, Rgba};
use pick_and_put_lib::TagFilteredWs;
use pick_and_put_lib::messages::{AnyMessage, CapturedImage};
use pick_and_put_lib::requests::{CameraCapture, CameraSide, MoveTo, Nozzle};

use imageproc::definitions::HasWhite;

const URI: &str = env!("WEBSOCKET_URI");

#[tokio::main]
pub async fn main() {
  imageproc::utils::load_image_or_panic("./init-pos.png");
}
