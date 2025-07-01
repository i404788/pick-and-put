use std::time::Duration;

use pick_and_put_lib::{PnpError, messages::ConveryStatusMsg, requests::Conveyor};

use crate::{ensure, neoden5_id, udp::get_udp_socket};

const ADDR: &str = "192.168.1.35:8035";
const T: Duration = Duration::from_millis(15);

pub async fn conveyor_execute(cmd: &Conveyor) -> Result<ConveryStatusMsg, PnpError> {
  let buf = get_conveyor_buf(cmd).await?;
  let socket = get_udp_socket(8035);
  socket.send_to(&buf, ADDR).await?;

  let resp = socket.recv_timeout(T).await?;
  from_bytes(&resp)
}

fn from_bytes(bytes: &[u8]) -> Result<ConveryStatusMsg, PnpError> {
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

  Ok(ConveryStatusMsg {
    // pcb_inside: bytes[19] == 0x01,
    track_1_active: bytes[13] == 0x01,
    track_2_active: bytes[14] == 0x01,
    track_3_active: bytes[15] == 0x01,

    width_initialized: bytes[17] == 0x01 && bytes[18] == 0x01,
    width_active: bytes[11] == 0x01 || bytes[12] == 0x01,
    width_zero: bytes[2] == 0x01 && bytes[3] == 0x01,
  })
}

async fn get_conveyor_buf(cmd: &Conveyor) -> Result<Vec<u8>, PnpError> {
  let mut out = Vec::with_capacity(16);
  out.push(neoden5_id().await);

  match cmd {
    Conveyor::Move {
      track,
      board_size: step_size,
      board_steps: steps,
    } => {
      assert!(track > &0 && track <= &4, "Track must be between 1 and 4");

      out.push(0x06); // Command type for Move
      out.push(track - 1);
      out.extend_from_slice(&step_size.to_le_bytes());
      out.extend_from_slice(&steps.to_le_bytes());

      // This is the speed
      out.extend_from_slice(&300f32.to_le_bytes());
      // This is the acceleration
      out.extend_from_slice(&3000f32.to_le_bytes());
    }
    Conveyor::Raise => {
      out.push(0x05);
      out.extend_from_slice(&50u8.to_le_bytes());
      out.extend_from_slice(&30u16.to_le_bytes());
      out.extend_from_slice(&180f32.to_le_bytes());
      out.extend_from_slice(&4000f32.to_le_bytes());
      out.extend_from_slice(&1500f32.to_le_bytes());
    }
    Conveyor::Lower => {
      out.push(0x05);
      out.extend_from_slice(&50u8.to_le_bytes());
      out.extend_from_slice(&30u16.to_le_bytes());
      out.extend_from_slice(&0f32.to_le_bytes());
      out.extend_from_slice(&4000f32.to_le_bytes());
      out.extend_from_slice(&1500f32.to_le_bytes());
    }
    Conveyor::Block => {
      out.push(0x02);
      out.push(0x01);
      out.push(0x00);
      out.push(0x00);
      out.push(0x00);
    }
    Conveyor::Unblock => {
      out.push(0x02);
      out.push(0xff);
      out.push(0x00);
      out.push(0x00);
      out.push(0x00);
    }
    Conveyor::TrackZero => {
      out.push(0x03);
      out.push(0x00);
    }
    Conveyor::TrackSize { size } => {
      assert!(
        (50.0..=150.0).contains(size),
        "Size must be between 50 and 150"
      );

      out.push(0x04);
      out.extend_from_slice(&25u8.to_le_bytes());
      out.extend_from_slice(&0u16.to_le_bytes());
      out.extend_from_slice(&(size - 50.0).to_le_bytes());

      out.extend_from_slice(&10f32.to_le_bytes());
      out.extend_from_slice(&200f32.to_le_bytes());
    }
  }

  Ok(out)
}
