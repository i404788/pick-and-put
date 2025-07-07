use std::fs;
use std::time::Duration;

use pick_and_put_lib::TagFilteredWs;
use pick_and_put_lib::requests::{Nozzle, PickUpPosition};

use tokio::time::sleep;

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

  // MoveTo::xy(40.0, 400.0);

  // let resp = ws
  //   .send_recv(CameraCapture {
  //     side: CameraSide::Left,
  //     brightness_prec: 0.5,
  //     flash_inner: true,
  //     flash_middle: true,
  //     flash_outer: false,
  //   })
  //   .await
  //   .unwrap();

  let id = 1;
  sleep(Duration::from_millis(500)).await;

  let mut cmd = PickUpPosition::new(id, 400.0, 400.0);
  // cmd.nozzle_down_speed = 1;
  ws.send_recv(cmd).await.unwrap();
  sleep(Duration::from_millis(2000)).await;

  ws.send_ignore(Nozzle::suck_stop(id)).await.unwrap();
}
