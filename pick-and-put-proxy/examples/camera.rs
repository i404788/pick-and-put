#![feature(random)]

use std::fs;

use pick_and_put_lib::TagFilteredWs;
use pick_and_put_lib::messages::{AnyMessage, CapturedImage};
use pick_and_put_lib::requests::{CameraCapture, CameraSide};

const URI: &str = "ws://192.168.3.199:8000";
#[tokio::main]
pub async fn main() {
  let mut ws = TagFilteredWs::new(32, URI).await.unwrap();

  // let package = commands::Move::new(300.0, 300.0);
  let cmd = CameraCapture {
    side: CameraSide::Back,
    brightness: 50,
    flash_inner: true,
    flash_middle: false,
    flash_outer: true,
  };

  loop {
    let msg = ws.send_recv(cmd.clone()).await.unwrap();
    if let AnyMessage::CapturedImage(CapturedImage { width, height, png }) = msg {
      println!("Image captured with width: {width}x{height}");
      fs::write("./output.png", png).unwrap();
    }
  }
}
