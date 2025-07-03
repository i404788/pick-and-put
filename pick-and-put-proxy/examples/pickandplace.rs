use std::fs;

use imageproc::definitions::{HasBlack, HasWhite};
use pick_and_put_lib::TagFilteredWs;
use pick_and_put_lib::messages::{AnyMessage, CapturedImage};
use pick_and_put_lib::requests::{CameraCapture, CameraSide, MoveTo, PickUp, Position};

use imageproc::image::{self, load};

const URI: &str = env!("WEBSOCKET_URI");

#[tokio::main]
pub async fn main() {
  let mut ws = TagFilteredWs::new(32, URI).await.unwrap();

  // let package = commands::Move::new(300.0, 300.0);
  // let cmd = PickUp::Position {
  //   nozzle_id: 1,
  //   rotation: 0.0,
  //   x: 300.0,
  //   y: 400.0,
  // };

  // let nozzle_id = 1;
  // let nozzle_offset = 20.0;
  let cmd = MoveTo::xy(300.0, 300.0);

  ws.send_ignore(cmd).await.unwrap();

  let resp = ws
    .send_recv(CameraCapture {
      side: CameraSide::Back,
      brightness_prec: 0.5,
      flash_inner: true,
      flash_middle: true,
      flash_outer: true,
    })
    .await
    .unwrap();

  if let AnyMessage::CapturedImage(CapturedImage { width, height, png }) = resp {
    let mut img = imageproc::image::load_from_memory(&png).unwrap();

    let (w, h) = (width as f32, height as f32);
    imageproc::drawing::draw_line_segment_mut(
      &mut img,
      (w / 2.0, 0.0),
      (w / 2.0, h),
      imageproc::image::Rgba::white(),
    );
    imageproc::drawing::draw_line_segment_mut(
      &mut img,
      (0.0, h / 2.0),
      (w, h / 2.0),
      imageproc::image::Rgba::white(),
    );

    img.save("output.png").unwrap();
  } else {
    println!("Unexpected response: {resp:?}");
  }
}
