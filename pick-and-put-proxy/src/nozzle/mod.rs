mod nozzle_routes;
mod nozzle_status;
mod nozzles_attached;
mod nozzles_memory;

pub use nozzle_routes::router;
pub use nozzles_attached::*;

use std::{collections::BTreeMap, time::Duration};

use log::{debug, warn};
use tokio::time::{Instant, sleep};

use crate::{PacketBuilder, ensure, seq, udp::get_udp_socket};

pub use nozzle_status::*;
pub use nozzles_memory::NozzleMemory;

const PORT: u16 = 8031;
const ADDR: &str = "192.168.1.31:8031";
const NOZZLE_COUNT: u8 = 8;

#[derive(Debug, Clone, Copy, serde::Deserialize, serde::Serialize)]
#[qubit::ts]
pub enum NozzleAction {
  SuckStart,
  SuckStop,
  Blow,
}

#[derive(Debug, Clone, Copy, serde::Deserialize, serde::Serialize)]
#[qubit::ts(optional_fields)]
pub struct NozzleRotate {
  pub id: u8,
  pub degrees: f32,

  pub speed: Option<u32>,
  pub acceleration: Option<u32>,
}

impl NozzleRotate {
  pub const BASE_SPEED: u32 = 500;
  pub const BASE_ACCEL: u32 = 1500;

  pub fn new(id: u8, degrees: f32) -> Self {
    Self {
      id,
      degrees,
      ..Default::default()
    }
  }
  pub fn zero(id: u8) -> Self {
    Self {
      id,
      degrees: 0.0,
      ..Default::default()
    }
  }

  pub fn with_speed_prec(mut self, prec: f32) -> Self {
    let prec = prec.clamp(0.0, 3.0);
    self.speed = Some((Self::BASE_SPEED as f32 * prec) as u32);
    self.acceleration = Some((Self::BASE_ACCEL as f32 * prec) as u32);

    self
  }
}

impl Default for NozzleRotate {
  fn default() -> Self {
    Self {
      id: 1,
      degrees: 0.0,
      speed: None,        // Default 100
      acceleration: None, // Default 100
    }
  }
}

#[derive(Default, Debug, Clone, Copy, serde::Deserialize, serde::Serialize)]
#[qubit::ts(optional_fields)]
pub struct NozzleMoveTo {
  pub id: u8,
  pub position: i16,

  pub speed: Option<u16>,
}

impl NozzleMoveTo {
  pub const DOWN_POS: i16 = 6;
  pub const UP_POS: i16 = 2006;

  #[allow(dead_code)]
  pub fn down(id: u8) -> Self {
    Self {
      id,
      position: Self::DOWN_POS,
      ..Default::default()
    }
  }

  pub fn up(id: u8) -> Self {
    Self {
      id,
      position: Self::UP_POS,
      ..Default::default()
    }
  }

  pub fn to(id: u8, position: i16) -> Self {
    Self {
      id,
      position,
      ..Default::default()
    }
  }
}

#[derive(Debug, Clone, Copy, serde::Deserialize, serde::Serialize)]
#[qubit::ts]
pub struct NozzleGetStatus {}

pub async fn action(id: u8, cmd: &NozzleAction) -> crate::Result<NozzleStatus> {
  let packet = get_nozzle_buf(id, cmd).await?;
  let socket = get_udp_socket(PORT);

  let resp = socket.send_recv(ADDR, &packet).await?;

  use nozzles_memory::NozzleMemoryState;
  NozzleMemory::get_mut(id).await.state = match &cmd {
    NozzleAction::SuckStart => NozzleMemoryState::SuckingUnknown,
    NozzleAction::SuckStop => NozzleMemoryState::Idle,
    NozzleAction::Blow => NozzleMemoryState::Idle,
  };

  nozzle_status_from_bytes(&resp)
}

pub async fn move_to(args: &NozzleMoveTo) -> crate::Result<NozzleStatus> {
  let socket = get_udp_socket(PORT);

  let cmd = get_nozzle_to_cmd(args);
  let resp = socket.send_recv(ADDR, &cmd).await?;

  NozzleMemory::get_mut(args.id).await.position = args.position;

  nozzle_status_from_bytes(&resp)
}

pub async fn get_status() -> crate::Result<NozzleStatus> {
  let socket = get_udp_socket(PORT);

  let cmd = [seq(), 0x01, 0x0, 0x0, 0x0];
  let resp = socket.send_recv(ADDR, &cmd).await?;
  socket.drain();

  nozzle_status_from_bytes(&resp)
}

pub async fn move_to_wait(args: &NozzleMoveTo) -> crate::Result<NozzleStatus> {
  move_to(args).await?;

  let started = Instant::now();
  loop {
    let pos = get_status().await?;
    let nozzle = pos.get_nozzle(args.id);

    debug!("Waiting {} -> {}", nozzle.actual, args.position);
    if nozzle.actual >= args.position - 10 && nozzle.actual <= args.position + 10 {
      break Ok(pos);
    }

    if started.elapsed() > Duration::from_secs(3) {
      warn!("Nozzle waiting timed out");
      break Ok(pos);
    }

    sleep(Duration::from_millis(100)).await;
  }
}

pub async fn rotate(args: &NozzleRotate) -> crate::Result<NozzleStatus> {
  ensure!(
    ARG,
    (1..=NOZZLE_COUNT).contains(&args.id),
    "Nozzle ID must be 1-8, got: {}",
    args.id
  );

  ensure!(
    ARG,
    args.degrees >= -270.0 && args.degrees <= 270.0,
    "Degrees must be between -360 and 360"
  );

  let cmd = {
    let mut out = PacketBuilder::<29>::new();
    out.push_seq();
    out.push(0x06);

    let id = (8 + args.id) as u64;
    out.extend(&id.to_le_bytes());

    // Speed
    out.extend(&(args.speed.unwrap_or(NozzleRotate::BASE_SPEED) as u64).to_le_bytes());
    // Acceleration
    out.extend(&(args.acceleration.unwrap_or(NozzleRotate::BASE_ACCEL) as u64).to_le_bytes());
    // Padding maybe?
    out.push(0x0);

    let degrees = (args.degrees * 100.0) as i16;
    out.extend(&degrees.to_le_bytes());

    // 00000000000000cb000000000000000e0000000000000000b0b90000000000000000000000000000
    // let degrees_bytes = degrees.to_le_bytes();
    // out.extend(&degrees_bytes);
    out.build()
  };

  let socket = get_udp_socket(PORT);
  let resp = socket.send_recv(ADDR, &cmd).await?;
  nozzle_status_from_bytes(&resp)
}

pub async fn initialize() -> crate::Result<()> {
  let socket = get_udp_socket(PORT);

  for id in 1..=8 {
    action(id, &NozzleAction::SuckStop).await?;

    let cmd = get_nozzle_to_cmd(&NozzleMoveTo::to(id, 3600));
    socket.send_to(ADDR, &cmd).await?;

    sleep(Duration::from_millis(50)).await;
    NozzleMemory::get_mut(id).await.position = 2600;
  }

  socket.send_recv(ADDR, &[seq(), 0x04]).await?;

  Ok(())
}

pub async fn reset() -> crate::Result<()> {
  for id in 1..=8u8 {
    action(id, &NozzleAction::SuckStop).await?;
  }

  initialize().await
}

async fn get_nozzle_buf(id: u8, action: &NozzleAction) -> crate::Result<Vec<u8>> {
  let mut out = Vec::with_capacity(16);
  out.push(seq());

  ensure!(
    ARG,
    (1..=NOZZLE_COUNT).contains(&id),
    "Nozzle ID must be 1-8, got: {id}"
  );

  match action {
    NozzleAction::SuckStart => {
      out.push(0x03);
      out.push(id - 1);
      out.push(0xff);
      out.push(0x05);
    }
    NozzleAction::SuckStop => {
      out.push(0x03);
      out.push(id - 1);
      out.push(0x00);
      out.push(0x05);
    }

    NozzleAction::Blow => {
      out.push(0x03);
      out.push(id - 1);
      out.push(0x01);
      out.push(0x05);
    }
  };

  Ok(out)
}

fn nozzle_status_from_bytes(bytes: &[u8]) -> crate::Result<NozzleStatus> {
  ensure!(
    bytes[0] == 0x0,
    "Expected first byte to be 0x0, got: {}",
    bytes[0]
  );

  let mut map = BTreeMap::new();

  map.insert(1, new_pos_from(bytes, 14, 46)?);
  map.insert(2, new_pos_from(bytes, 16, 48)?);
  map.insert(3, new_pos_from(bytes, 18, 50)?);
  map.insert(4, new_pos_from(bytes, 20, 52)?);
  map.insert(5, new_pos_from(bytes, 22, 54)?);
  map.insert(6, new_pos_from(bytes, 24, 56)?);
  map.insert(7, new_pos_from(bytes, 26, 58)?);
  map.insert(8, new_pos_from(bytes, 28, 60)?);

  Ok(NozzleStatus::new(map))
}

fn new_pos_from(bytes: &[u8], target: usize, actual: usize) -> crate::Result<NozzlePos> {
  let target = i16::from_le_bytes([bytes[target], bytes[target + 1]]);
  let actual = i16::from_le_bytes([bytes[actual], bytes[actual + 1]]);

  Ok(NozzlePos { target, actual })
}

fn get_nozzle_to_cmd(args: &NozzleMoveTo) -> [u8; 35] {
  let mut out = PacketBuilder::<35>::new();

  out.push(seq());
  out.push(0x06);
  out.extend(&(args.id as u64).to_le_bytes());

  out.extend(&(args.speed.unwrap_or(300).clamp(0, 300) as u64).to_le_bytes());
  // Possibly speed?
  out.extend(&0u64.to_le_bytes());
  // Padding maybe?
  out.push(0x0);
  out.extend(&(args.position as i64).clamp(-800i64, 2600i64).to_le_bytes());

  out.build()
}
