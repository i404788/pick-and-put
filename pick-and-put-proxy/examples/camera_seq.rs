use std::fs;
use std::time::Duration;

use pick_and_put_lib::TagFilteredWs;
use pick_and_put_lib::messages::{AnyMessage, CapturedImage};
use pick_and_put_lib::requests::{CameraCapture, CameraCaptureNozzles, CameraSide};
use tokio::time::sleep;

const URI: &str = env!("WEBSOCKET_URI");

#[tokio::main]
pub async fn main() {
  let mut ws = TagFilteredWs::new(88, URI).await.unwrap();

  // let package = commands::Move::new(300.0, 300.0);
  let cmd = CameraCaptureNozzles {
    nozzle_ids: vec![0, 1, 2, 3, 4, 5, 6, 7],
    args: CameraCapture {
      side: CameraSide::Back,
      brightness_prec: 1.0,
      flash_inner: true,
      flash_middle: true,
      flash_outer: true,
    },
  };

  ws.send_ignore(cmd.clone()).await.unwrap();
  let mut i: u8 = 0;
  loop {
    let msg = ws.next().await.unwrap();
    if let AnyMessage::CapturedImage(CapturedImage { width, height, png }) = msg {
      println!("Image captured with width: {width}x{height}");
      fs::write(format!("./output-{i}.png"), png).unwrap();
      i += 1;
    } else {
      println!("Received unexpected message: {:?}", msg);
    }
  }
}
