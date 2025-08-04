mod conveyor_routes;

pub mod routes {
  pub use super::conveyor_routes::*;
}

use crate::{PacketBuilder, ensure, seq, udp::get_udp_socket};

const ADDR: &str = "192.168.1.35:8035";

#[qubit::ts]
#[derive(Debug, Clone, Copy, serde::Deserialize, serde::Serialize)]
pub struct ConveyorStatus {
  // pcb_inside: bool,
  pub track_1_active: bool,
  pub track_2_active: bool,
  pub track_3_active: bool,

  pub width_initialized: bool,
  pub width_active: bool,
  pub width_zero: bool,
}

pub async fn conveyor_set_track_size(track_size: f32) -> crate::Result<ConveyorStatus> {
  assert!(
    (50.0..=150.0).contains(&track_size),
    "Size must be between 50 and 150"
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

  conveyor_status_from_bytes(&resp)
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

pub async fn conveyor_action(cmd: &ConveyorAction) -> crate::Result<ConveyorStatus> {
  let cmd = get_conveyor_buf(cmd).await?;
  let socket = get_udp_socket(8035);
  let resp = socket.send_recv(ADDR, &cmd).await?;

  conveyor_status_from_bytes(&resp)
}

#[qubit::ts(optional_fields)]
#[derive(Default, Debug, Clone, Copy, serde::Deserialize, serde::Serialize)]
pub struct Move {
  pub track: u8,
  pub board_size: u16,
  pub board_steps: Option<f32>,
  pub speed: Option<f32>,
  pub acceleration: Option<f32>,
}

pub async fn conveyor_move(arg: &Move) -> crate::Result<ConveyorStatus> {
  ensure!(
    ARG,
    arg.track > 0 && arg.track <= 4,
    "Track must be between 1 and 4"
  );

  let cmd: [u8; 17] = {
    let mut out = PacketBuilder::<17>::new();
    out.push_seq();
    out.push(0x06);
    out.push(arg.track - 1);

    out.extend(&arg.board_size.to_le_bytes());
    out.extend(&arg.board_steps.unwrap_or(1.0).to_le_bytes());
    out.extend(&arg.speed.unwrap_or(500.0).to_le_bytes());
    out.extend(&arg.acceleration.unwrap_or(1500.0).to_le_bytes());

    out.build()
  };

  let socket = get_udp_socket(8035);
  let resp = socket.send_recv(ADDR, &cmd).await?;

  conveyor_status_from_bytes(&resp)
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
    // pcb_inside: bytes[19] == 0x01,
    track_1_active: bytes[13] == 0x01,
    track_2_active: bytes[14] == 0x01,
    track_3_active: bytes[15] == 0x01,

    width_initialized: bytes[17] == 0x01 && bytes[18] == 0x01,
    width_active: bytes[11] == 0x01 || bytes[12] == 0x01,
    width_zero: bytes[2] == 0x01 && bytes[3] == 0x01,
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
