#![feature(random)]

use std::fs;
use std::time::Duration;

use pick_and_put_lib::TagFilteredWs;
use pick_and_put_lib::messages::{AnyMessage, CapturedImage};
use pick_and_put_lib::requests::{CameraCapture, CameraSide};
use tokio::time::sleep;

const URI: &str = env!("WEBSOCKET_URI");

#[tokio::main]
pub async fn main() {
  let mut ws = TagFilteredWs::new(32, URI).await.unwrap();

  // let package = commands::Move::new(300.0, 300.0);
  let cmd = CameraCapture {
    side: CameraSide::Back,
    brightness_prec: 50.0,
    flash_inner: true,
    flash_middle: true,
    flash_outer: true,
  };

  loop {
    let msg = ws.send_recv(cmd.clone()).await.unwrap();
    if let AnyMessage::CapturedImage(CapturedImage { width, height, png }) = msg {
      println!("Image captured with width: {width}x{height}");
      fs::write("./output.png", png).unwrap();
    } else {
      println!("Received unexpected message: {:?}", msg);
    }

    sleep(Duration::from_millis(100)).await;
  }
}
