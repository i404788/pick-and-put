mod conveyor_routes;

use std::time::Duration;

pub use conveyor_routes::router;
use tokio::{
  task::yield_now,
  time::{Instant, sleep},
};

use crate::{PacketBuilder, ensure, seq, udp::get_udp_socket};

const ADDR: &str = "192.168.1.35:8035";

#[qubit::ts]
#[derive(Debug, Clone, Copy, serde::Deserialize, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ConveyorStatus {
  pub track_1_active: bool,
  pub track_2_active: bool,
  pub track_3_active: bool,

  pub width_initialized: bool,
  pub width_active: bool,
  /// Wether the track has zeroed.
  pub width_zero: bool,

  /// The canner just after the entrance.
  pub scanner_entrance: bool,
  /// The scanner just before the raising block.
  pub scanner_raise: bool,
  /// The scanner just before the pcb blocker.
  pub scanner_blocker: bool,
  /// The scanner just before the exit.
  pub scanner_exit: bool,
}

pub async fn conveyor_set_track_size(track_size: f32) -> crate::Result<ConveyorStatus> {
  ensure!(
    ARG,
    (50.0..=200.0).contains(&track_size),
    "Size must be between 50 and 200, got: {track_size}",
  );

  let cmd: [u8; 17] = {
    let mut out = PacketBuilder::<17>::new();
    out.push_seq();
    out.push(0x04);
    out.extend(&25u8.to_le_bytes());
    out.extend(&0u16.to_le_bytes());
    out.extend(&(track_size - 50.0).to_le_bytes());

    out.extend(&10f32.to_le_bytes());
    out.extend(&200f32.to_le_bytes());

    out.build()
  };

  let socket = get_udp_socket(8035);
  let resp = socket.send_recv(ADDR, &cmd).await?;

  let resp = conveyor_status_from_bytes(&resp)?;
  ensure!(
    resp.width_initialized,
    "Conveyor has not initialized yet. Please zero the track",
  );

  Ok(resp)
}

#[qubit::ts]
#[derive(Debug, Clone, Copy, serde::Deserialize, serde::Serialize)]
pub enum ConveyorAction {
  Raise,
  Lower,
  Block,
  Unblock,
  TrackZero,
}

pub async fn conveyor_action(action: &ConveyorAction) -> crate::Result<ConveyorStatus> {
  let cmd = get_conveyor_buf(action).await?;
  let socket = get_udp_socket(8035);
  let resp = socket.send_recv(ADDR, &cmd).await?;

  if matches!(action, ConveyorAction::TrackZero) {
    sleep(Duration::from_millis(100)).await; // Wait for the command to be processed
    return wait_until_idle().await;
  }

  conveyor_status_from_bytes(&resp)
}

#[qubit::ts(optional_fields)]
#[derive(Default, Debug, Clone, Copy, serde::Deserialize, serde::Serialize)]
pub struct ConveyorMoveArgs {
  pub speed: Option<f32>,
  pub board_size: i16,
  pub board_steps: Option<f32>,
  pub acceleration: Option<f32>,
}

impl ConveyorMoveArgs {
  pub fn new(mm: i16) -> Self {
    Self {
      board_size: mm,
      speed: Some(500.0),
      acceleration: Some(1500.0),
      board_steps: None,
    }
  }
  pub fn new_step(mm: i16, steps: f32) -> Self {
    Self {
      board_size: mm,
      speed: Some(500.0),
      acceleration: Some(1500.0),
      board_steps: Some(steps),
    }
  }
}

pub async fn conveyor_move(track: u8, args: &ConveyorMoveArgs) -> crate::Result<ConveyorStatus> {
  ensure!(
    ARG,
    track > 0 && track <= 4,
    "Track must be between 1 and 4"
  );

  let cmd: [u8; 17] = {
    let mut out = PacketBuilder::<17>::new();
    out.push_seq();
    out.push(0x06);
    out.push(track - 1);

    let board_steps = args.board_size as f32 * args.board_steps.unwrap_or(1.0);

    out.extend(&args.board_size.to_le_bytes());
    out.extend(&board_steps.to_le_bytes());
    out.extend(&args.speed.unwrap_or(500.0).to_le_bytes());
    out.extend(&args.acceleration.unwrap_or(1500.0).to_le_bytes());

    out.build()
  };

  let socket = get_udp_socket(8035);
  let resp = socket.send_recv(ADDR, &cmd).await?;

  conveyor_status_from_bytes(&resp)
}

pub async fn conveyor_status() -> crate::Result<ConveyorStatus> {
  let socket = get_udp_socket(8035);
  let resp = socket.send_recv(ADDR, &[seq(), 0x01]).await?;

  conveyor_status_from_bytes(&resp)
}

pub async fn move_and_wait(
  tracks: &[u8],
  args: &ConveyorMoveArgs,
) -> crate::Result<ConveyorStatus> {
  for track in tracks {
    conveyor_move(*track, args).await?;
  }

  sleep(Duration::from_millis(100)).await; // Wait for the command to be processed
  wait_until_idle().await
}

pub async fn wait_until_idle() -> crate::Result<ConveyorStatus> {
  let started = Instant::now();
  loop {
    let resp = conveyor_status().await?;
    let is_active =
      resp.width_active || resp.track_1_active || resp.track_2_active || resp.track_3_active;

    if !is_active {
      return Ok(resp);
    }

    if started.elapsed().as_secs() > 5 {
      return Err(crate::PnpError::Timeout(
        "Conveyor move wait timed out".into(),
      ));
    }

    yield_now().await;
  }
}

fn conveyor_status_from_bytes(bytes: &[u8]) -> crate::Result<ConveyorStatus> {
  ensure!(
    bytes[0] == 0x0,
    "Expected first byte to be 0x0, got: {}",
    bytes[0]
  );

  ensure!(
    bytes.len() >= 20,
    "Expected at least 20 bytes, got: {}",
    bytes.len()
  );

  Ok(ConveyorStatus {
    track_1_active: bytes[13] == 0x01,
    track_2_active: bytes[14] == 0x01,
    track_3_active: bytes[15] == 0x01,

    width_initialized: bytes[17] == 0x01 && bytes[18] == 0x01,
    width_active: bytes[11] == 0x01 || bytes[12] == 0x01,
    width_zero: bytes[2] == 0x01 && bytes[3] == 0x01,

    scanner_entrance: bytes[1] == 0x01,
    scanner_raise: bytes[4] == 0x01,
    scanner_blocker: bytes[5] == 0x01,
    scanner_exit: bytes[6] == 0x01,
  })
}

async fn get_conveyor_buf(cmd: &ConveyorAction) -> crate::Result<Vec<u8>> {
  let mut out = Vec::with_capacity(16);
  out.push(seq());

  match cmd {
    ConveyorAction::Raise => {
      out.push(0x05);
      out.extend_from_slice(&50u8.to_le_bytes());
      out.extend_from_slice(&30u16.to_le_bytes());
      out.extend_from_slice(&180f32.to_le_bytes());
      out.extend_from_slice(&4000f32.to_le_bytes());
      out.extend_from_slice(&1500f32.to_le_bytes());
    }
    ConveyorAction::Lower => {
      out.push(0x05);
      out.extend_from_slice(&50u8.to_le_bytes());
      out.extend_from_slice(&30u16.to_le_bytes());
      out.extend_from_slice(&0f32.to_le_bytes());
      out.extend_from_slice(&4000f32.to_le_bytes());
      out.extend_from_slice(&1500f32.to_le_bytes());
    }
    ConveyorAction::Block => {
      out.push(0x02);
      out.push(0x01);
      out.push(0x00);
      out.push(0x00);
      out.push(0x00);
    }
    ConveyorAction::Unblock => {
      out.push(0x02);
      out.push(0xff);
      out.push(0x00);
      out.push(0x00);
      out.push(0x00);
    }
    ConveyorAction::TrackZero => {
      out.push(0x03);
      out.push(0x00);
    }
  }

  Ok(out)
}
