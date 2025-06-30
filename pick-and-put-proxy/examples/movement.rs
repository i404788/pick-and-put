#![feature(random)]

use std::time::Duration;

use pick_and_put_lib::TagFilteredWs;
use pick_and_put_lib::messages::AnyMessage;
use pick_and_put_lib::requests::{MoveTo, Position};
use tokio::time::sleep;

const URI: &str = "ws://192.168.3.199:8000";

#[tokio::main]
pub async fn main() {
  tokio::spawn(async {
    continues_move().await;
  });

  let mut ws = TagFilteredWs::new(32, URI).await.unwrap();

  loop {
    let resp = ws.send_recv(Position::Retreive.into()).await.unwrap();

    if let AnyMessage::Position(pos) = resp {
      println!("Position: {:>4.0}:{:<4.0}", pos.current_x, pos.current_y);
    } else {
      eprintln!("Unexpected response: {resp:?}");
    }

    sleep(Duration::from_millis(200)).await;
  }
}

const PATH: [(f32, f32); 4] = [(300.0, 300.0), (30.0, 400.0), (500.0, 500.0), (300.0, 30.0)];

pub async fn continues_move() {
  let mut ws = TagFilteredWs::new(889, URI).await.unwrap();
  let mut cursor = 0;
  loop {
    // let package = commands::Move::new(300.0, 300.0);
    let (x, y) = PATH[cursor % PATH.len()];
    cursor += 1;
    println!("--- Moving to position {x}:{y} ---");

    let cmd = MoveTo::xy(x, y);
    ws.send_ignore(cmd).await.unwrap();

    sleep(Duration::from_secs(3)).await;
  }
}
