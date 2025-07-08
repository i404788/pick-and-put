use pick_and_put_lib::{
  PnpError,
  messages::ConveyorStatus,
  requests::{ConveyorAction, ConveyorActionType, ConveyorMove, ConveyorSetTrackSize},
};

use crate::{PacketBuilder, ensure, neoden5_id, udp::get_udp_socket};

const ADDR: &str = "192.168.1.35:8035";

pub async fn conveyor_action(cmd: &ConveyorAction) -> Result<ConveyorStatus, PnpError> {
  let cmd = get_conveyor_buf(cmd).await?;
  let socket = get_udp_socket(8035);
  let resp = socket.send_recv(ADDR, &cmd).await?;

  conveyor_status_from_bytes(&resp)
}

pub async fn conveyor_set_track_size(
  args: &ConveyorSetTrackSize,
) -> Result<ConveyorStatus, PnpError> {
  assert!(
    (50.0..=150.0).contains(&args.track_size),
    "Size must be between 50 and 150"
  );

  let cmd: [u8; 19] = {
    let mut out = PacketBuilder::<19>::new();
    out.push_seq();
    out.push(0x04);
    out.extend(&25u8.to_le_bytes());
    out.extend(&0u16.to_le_bytes());
    out.extend(&(args.track_size - 50.0).to_le_bytes());

    out.extend(&10f32.to_le_bytes());
    out.extend(&200f32.to_le_bytes());

    out.build()
  };

  let socket = get_udp_socket(8035);
  let resp = socket.send_recv(ADDR, &cmd).await?;

  conveyor_status_from_bytes(&resp)
}

pub async fn conveyor_move(arg: &ConveyorMove) -> Result<ConveyorStatus, PnpError> {
  ensure!(
    ARG,
    arg.track > 0 && arg.track <= 4,
    "Track must be between 1 and 4"
  );

  let cmd: [u8; 19] = {
    let mut out = PacketBuilder::<19>::new();
    out.push_seq();
    out.push(0x06);
    out.push(arg.track - 1);

    out.extend(&arg.board_size.to_le_bytes());
    out.extend(&arg.board_steps.to_le_bytes());
    out.extend(&arg.speed.to_le_bytes());
    out.extend(&arg.acceleration.to_le_bytes());

    out.build()
  };

  let socket = get_udp_socket(8035);
  let resp = socket.send_recv(ADDR, &cmd).await?;

  conveyor_status_from_bytes(&resp)
}

fn conveyor_status_from_bytes(bytes: &[u8]) -> Result<ConveyorStatus, PnpError> {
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

async fn get_conveyor_buf(cmd: &ConveyorAction) -> Result<Vec<u8>, PnpError> {
  let mut out = Vec::with_capacity(16);
  out.push(neoden5_id().await);

  match cmd.action {
    ConveyorActionType::Raise => {
      out.push(0x05);
      out.extend_from_slice(&50u8.to_le_bytes());
      out.extend_from_slice(&30u16.to_le_bytes());
      out.extend_from_slice(&180f32.to_le_bytes());
      out.extend_from_slice(&4000f32.to_le_bytes());
      out.extend_from_slice(&1500f32.to_le_bytes());
    }
    ConveyorActionType::Lower => {
      out.push(0x05);
      out.extend_from_slice(&50u8.to_le_bytes());
      out.extend_from_slice(&30u16.to_le_bytes());
      out.extend_from_slice(&0f32.to_le_bytes());
      out.extend_from_slice(&4000f32.to_le_bytes());
      out.extend_from_slice(&1500f32.to_le_bytes());
    }
    ConveyorActionType::Block => {
      out.push(0x02);
      out.push(0x01);
      out.push(0x00);
      out.push(0x00);
      out.push(0x00);
    }
    ConveyorActionType::Unblock => {
      out.push(0x02);
      out.push(0xff);
      out.push(0x00);
      out.push(0x00);
      out.push(0x00);
    }
    ConveyorActionType::TrackZero => {
      out.push(0x03);
      out.push(0x00);
    }
  }

  Ok(out)
}
