#![feature(random)]

use std::fs;

use pick_and_put_lib::TagFilteredWs;
use pick_and_put_lib::messages::{AnyMessage, CapturedImage};
use pick_and_put_lib::requests::{CameraCapture, CameraSide, MoveTo, PickUp, Position};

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

  let nozzle_id = 1;
  let nozzle_offset = 20.0;
  let orig_x = 300.0;
  let tran_x = orig_x - nozzle_offset * (nozzle_id as f32 - 4.0);

  println!("Transformed X for nozzle {nozzle_id}: {tran_x}");
  let cmd = MoveTo::xy(tran_x, 520.0);

  ws.send_ignore(cmd).await.unwrap();

  let resp = ws
    .send_recv(CameraCapture {
      brightness_prec: 50.0,
      flash_inner: true,
      flash_middle: true,
      flash_outer: true,
      side: CameraSide::Back,
    })
    .await
    .unwrap();

  if let AnyMessage::CapturedImage(CapturedImage { width, height, png }) = resp {
    fs::write("./output.png", png).unwrap();
  } else {
    println!("Unexpected response: {resp:?}");
  }
}
