use std::fs;
use std::time::Duration;

use pick_and_put_lib::messages::CapturedImage;
use pick_and_put_lib::requests::{CameraCapture, CameraCaptureAllNozzles, CameraSide};
use pick_and_put_proxy::tagged_ws::TagFilteredWs;
use tokio::time::sleep;

const URI: &str = env!("WEBSOCKET_URI");

#[tokio::main]
pub async fn main() {
  let mut ws = TagFilteredWs::new(88, URI).await.unwrap();

  // let package = commands::Move::new(300.0, 300.0);
  let cmd = CameraCaptureAllNozzles {
    args: CameraCapture {
      side: CameraSide::Back,
      brightness_prec: 1.0,
      flash_inner: true,
      flash_middle: true,
      flash_outer: true,
    },
  };

  ws.send_ignore(cmd.clone()).await.unwrap();
  loop {
    let msg = ws.next().await.unwrap();
    if let AnyMessage::CapturedImage(CapturedImage {
      png,
      width,
      height,
      nozzle_id: Some(nozzle_id),
    }) = msg
    {
      println!("Image captured with width: {width}x{height}");
      fs::write(format!("./output-{nozzle_id}.png"), png).unwrap();
    } else {
      println!("Received unexpected message: {:?}", msg);
    }
  }
}
