mod head_memory;
mod head_move_to;
mod head_routes;
mod initialize;
mod offsets;

pub use head_routes::router;

pub use head_move_to::*;
pub use initialize::initialize;

use std::{fmt::Display, time::Duration};

use log::{debug, warn};
use tokio::time::sleep;

use crate::{Notifier, PacketBuilder, ensure, seq, udp::get_udp_socket};

#[qubit::ts]
#[derive(Debug, Clone, Copy, serde::Deserialize, serde::Serialize)]
pub struct HeadPosition {
  pub current_x: f32,
  pub target_x: f32,
  pub current_y: f32,
  pub target_y: f32,
}

impl Display for HeadPosition {
  fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
    f.debug_struct("Pos")
      .field("x", &self.current_x)
      .field("y", &self.current_y)
      .finish()
  }
}

pub(crate) const ADDR: &str = "192.168.1.32:8032";
pub(crate) const PORT: u16 = 8032;

pub(crate) static POSITION: Notifier<HeadPosition> = Notifier::new();

macro_rules! send_forget {
  ($msg: expr) => {
    let _ = POSITION.send($msg).await;
  };
}

pub async fn wait_until(x: f32, y: f32, align: Align) -> crate::Result<()> {
  let started = tokio::time::Instant::now();
  let (x, y) = get_aligned_xy(x, y, &align)?;
  loop {
    sleep(Duration::from_millis(100)).await;
    let pos = get_position().await?;
    send_forget!(&pos);

    debug!("Waiting for pos {x}:{y}: {pos}");
    if pos.current_x >= x - 4.0
      && pos.current_x <= x + 4.0
      && pos.current_y >= y - 4.0
      && pos.current_y <= y + 4.0
    {
      debug!("Reached position: {}, {}", pos.current_x, pos.current_y);
      sleep(Duration::from_millis(100)).await;
      return Ok(());
    }

    if started.elapsed() > Duration::from_secs(5) {
      warn!("Waited too long for head to reach position {x}:{y} (current: {pos})");
      return Err(crate::PnpError::Timeout(format!(
        "Head did not reach position {x}:{y} in time"
      )));
    }
  }
}

pub async fn move_to(args: &HeadMoveTo) -> crate::Result<()> {
  let HeadMoveTo {
    acceleration,
    speed,
    x,
    y,
    align,
  } = *args;

  let udp = get_udp_socket(PORT);

  let (x, y) = get_aligned_xy(x, y, &align)?;

  ensure!(ARG, y >= 0.0, "Y must be non-negative (got: {y})");
  ensure!(ARG, y <= 600.0, "Y must be no more than 600.0 (got {y})");
  ensure!(ARG, x >= 0.0, "X must be non-negative (got: {x})");
  ensure!(ARG, x <= 615.0, "X must be no more than 615.0 (got {x})");

  if head_memory::is_there(x, y) {
    return Ok(());
  }

  head_memory::set_memory(x, y);
  assert_nozzles_up().await?;

  let cmd = get_move_cmd(seq(), x, y, speed, acceleration);

  udp.send_to(ADDR, &cmd).await?;
  debug!("Sent move command: {x}:{y} (sp: {speed:?}) (acc: {acceleration:?})");

  let mut buff = [0u8; 1024];
  let size = udp.recv_buff(&mut buff).await?;

  let pos = parse_move_resp(&buff[..size])?;
  send_forget!(&pos);

  Ok(())
}

async fn assert_nozzles_up() -> crate::Result<()> {
  use super::nozzle::{NozzleMemory, NozzleMoveTo, move_to};

  let nozzles = NozzleMemory::get_nozzles_down().await;
  if !nozzles.is_empty() {
    warn!("!! Nozzles down {nozzles:#?} !!");
  }

  // if !nozzles.is_empty() {
  for nz_id in 1..=8 {
    // warn!("Moving {nz_id} up before moving");
    move_to(&NozzleMoveTo::up(nz_id)).await?;
  }

  sleep(Duration::from_millis(50)).await;
  // }

  Ok(())
}

pub async fn get_position() -> crate::Result<HeadPosition> {
  let udp = get_udp_socket(PORT);

  let id = seq();
  let cmd = [id, 0];

  udp.send_to(ADDR, &cmd).await?;

  let mut buff = [0u8; 1024];
  let size = udp.recv_buff(&mut buff).await?;

  let pos = parse_move_resp(&buff[..size])?;
  send_forget!(&pos);

  Ok(pos)
}

pub async fn move_and_wait(args: &HeadMoveTo) -> crate::Result<()> {
  move_to(args).await?;
  wait_until(args.x, args.y, args.align).await
}

// TODO: Discouraged to use
async fn wait_until_still() -> crate::Result<HeadPosition> {
  let msg = get_position().await?;
  let mut last_x = msg.current_x;
  let mut last_y = msg.current_y;
  dbg!("Moving start", last_x, last_y);

  // let started = Instant::now();
  loop {
    sleep(Duration::from_millis(200)).await;
    let msg = get_position().await?;

    if msg.current_x == last_x && msg.current_y == last_y {
      debug!("Reached position: {}, {}", msg.current_x, msg.current_y);
      sleep(Duration::from_millis(50)).await; // Wait for standstill
      return Ok(msg);
    }

    last_x = msg.current_x;
    last_y = msg.current_y;
  }
}

fn get_aligned_xy(x: f32, y: f32, align: &Align) -> crate::Result<(f32, f32)> {
  match align {
    Align::Center => Ok((x, y)),
    Align::CamLeft => Ok((x - offsets::CAMERA_LEFT_OFFSET_X, y)),
    Align::CamRight => Ok((x - offsets::CAMERA_RIGHT_OFFSET_X, y)),
    Align::Nozzle(id) => offsets::nozzle_offset_xy(x, y, *id),
  }
}

pub fn is_head_xy_ok(x: f32, y: f32, align: &Align) -> crate::Result<bool> {
  let (x, y) = get_aligned_xy(x, y, align)?;
  Ok(y >= 0.0 && y <= 600.0 && x >= 0.0 && x <= 615.0)
}

fn parse_move_resp(bytes: &[u8]) -> crate::Result<HeadPosition> {
  if bytes[0] != 0x0 {
    log::warn!("Invalid response header: {}", bytes[0]);
    log::warn!("Response: {bytes:?}");
    return Ok(HeadPosition {
      current_x: 0.0,
      target_x: 0.0,
      current_y: 0.0,
      target_y: 0.0,
    });
  }

  let target_x = f32::from_le_bytes(bytes[8..12].try_into().unwrap());
  let current_x = f32::from_le_bytes(bytes[12..16].try_into().unwrap());

  let target_y = f32::from_le_bytes(bytes[20..24].try_into().unwrap());
  let current_y = f32::from_le_bytes(bytes[24..28].try_into().unwrap());

  let _unknown = f32::from_le_bytes(bytes[28..32].try_into().unwrap());
  let _unknown = f32::from_le_bytes(bytes[32..36].try_into().unwrap());

  Ok(HeadPosition {
    target_x,
    current_x,
    target_y,
    current_y,
  })
}

fn get_move_cmd(id: u8, x: f32, y: f32, speed: Option<f32>, acceleration: Option<f32>) -> [u8; 29] {
  let mut out: PacketBuilder<29> = PacketBuilder::new();

  out.push(id);
  out.push(4u8);
  out.push(1u8);
  out.push(1u8);
  out.push(0u8);

  out.extend(&x.clamp(0.0, 600.0).to_le_bytes());
  out.extend(&y.clamp(0.0, 615.0).to_le_bytes());

  out.extend(&speed.unwrap_or(HeadMoveTo::BASE_SPEED).to_le_bytes()); // Speed x
  out.extend(&speed.unwrap_or(HeadMoveTo::BASE_SPEED).to_le_bytes()); // Speed y
  out.extend(&acceleration.unwrap_or(HeadMoveTo::BASE_ACCEL).to_le_bytes()); // Acceleration x
  out.extend(&acceleration.unwrap_or(HeadMoveTo::BASE_ACCEL).to_le_bytes()); // Acceleration y

  out.build()
}
