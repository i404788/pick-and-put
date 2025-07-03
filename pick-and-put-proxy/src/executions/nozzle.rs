use std::time::Duration;

use pick_and_put_lib::{
  PnpError,
  messages::{NozzlePos, NozzleStatusMsg},
  requests::Nozzle,
};

use crate::{ensure, neoden5_id, udp::get_udp_socket};

const ADDR: &str = "192.168.1.31:8031";

pub async fn nozzle_execute(cmd: &Nozzle) -> Result<(), PnpError> {
  let cmd = get_nozzle_buf(cmd).await?;
  let socket = get_udp_socket(8031);

  socket.send_to(ADDR, &cmd).await?;
  Ok(())
  // let resp = socket.recv_timeout(TIMEOUT).await?;
  // from_bytes(&resp)
}

fn new_pos_from(bytes: &[u8], target: usize, actual: usize) -> Result<NozzlePos, PnpError> {
  let target = f32::from_le_bytes(bytes[target..target + 2].try_into()?);
  let actual = f32::from_le_bytes(bytes[actual..actual + 2].try_into()?);

  Ok(NozzlePos {
    target: target as u16,
    actual: actual as u16,
  })
}

fn from_bytes(bytes: &[u8]) -> Result<NozzleStatusMsg, PnpError> {
  // ensure!(
  //   bytes[0] == 0x0,
  //   "Expected first byte to be 0x0, got: {}",
  //   bytes[0]
  // );

  // ensure!(
  //   bytes.len() == 62,
  //   "Expected exactly 62 bytes, got: {}",
  //   bytes.len()
  // );

  Ok(NozzleStatusMsg {
    nozzle1: new_pos_from(bytes, 14, 46)?,
    nozzle2: new_pos_from(bytes, 16, 48)?,
    nozzle3: new_pos_from(bytes, 18, 50)?,
    nozzle4: new_pos_from(bytes, 20, 52)?,
    nozzle5: new_pos_from(bytes, 22, 54)?,
    nozzle6: new_pos_from(bytes, 24, 56)?,
    nozzle7: new_pos_from(bytes, 26, 58)?,
    nozzle8: new_pos_from(bytes, 28, 60)?,
  })
}

async fn get_nozzle_buf(cmd: &Nozzle) -> Result<Vec<u8>, PnpError> {
  let mut out = Vec::with_capacity(16);
  out.push(neoden5_id().await);

  let nozzle_id = match cmd {
    Nozzle::Suck { id }
    | Nozzle::SuckStop { id }
    | Nozzle::Rotate { id, .. }
    | Nozzle::Blow { id }
    | Nozzle::Down { id }
    | Nozzle::Position { id, .. }
    | Nozzle::Up { id } => Some(*id),

    Nozzle::Status => None,
  };

  if let Some(id) = nozzle_id {
    ensure!(ARG, id > 0 && id <= 8, "Nozzle ID must be 1-8, got: {}", id);
  }

  match cmd {
    Nozzle::Suck { id } => {
      out.push(0x03);
      out.push(*id);
      out.push(0xff);
      out.push(0x05);
    }
    Nozzle::SuckStop { id } => {
      ensure!(
        ARG,
        id > &0 && id <= &8,
        "Nozzle ID must be between 1 and 8, got: {}",
        id
      );
      out.push(0x03);
      out.push(*id);
      out.push(0x00);
      out.push(0x05);
    }
    Nozzle::Down { id, .. } => {
      out.push(0x06);
      out.extend_from_slice(&(*id as u64).to_le_bytes());

      // WHAT are these?
      out.extend_from_slice(&72u64.to_le_bytes());
      out.extend_from_slice(&21u64.to_le_bytes());
      // Padding maybe?
      out.push(0x0);
      out.extend_from_slice(&6u64.to_le_bytes());
    }
    Nozzle::Up { id, .. } => {
      out.push(0x06);
      out.extend_from_slice(&(*id as u64).to_le_bytes());

      // WHAT are these?
      out.extend_from_slice(&72u64.to_le_bytes());
      out.extend_from_slice(&21u64.to_le_bytes());
      // Padding maybe?
      out.push(0x0);
      out.extend_from_slice(&2006u64.to_le_bytes());
    }
    Nozzle::Position { id, pos } => {
      out.push(0x06);
      out.extend_from_slice(&(*id as u64).to_le_bytes());

      // WHAT are these?
      out.extend_from_slice(&72u64.to_le_bytes());
      out.extend_from_slice(&21u64.to_le_bytes());
      // Padding maybe?
      out.push(0x0);
      out.extend_from_slice(&pos.clamp(&0u64, &2600u64).to_le_bytes());
    }
    Nozzle::Blow { id } => {
      out.push(0x03);
      out.push(id - 1);
      out.push(0x01);
      out.push(0x05);
    }
    Nozzle::Rotate { id, degrees } => {
      out.push(0x06);

      let id = (0x10 - id) as u64;
      out.extend_from_slice(&id.to_le_bytes());

      // WHAT are these?
      out.extend_from_slice(&203u64.to_le_bytes());
      out.extend_from_slice(&14u64.to_le_bytes());
      // Padding maybe?
      out.push(0x0);

      let degrees = (degrees * 100.0) as i16;
      out.extend_from_slice(&degrees.to_le_bytes());

      // 00000000000000cb000000000000000e0000000000000000b0b90000000000000000000000000000
      let degrees_bytes = degrees.to_le_bytes();
      out.extend_from_slice(&degrees_bytes);
    }
    Nozzle::Status => out.extend_from_slice(&[0x01, 0xff, 0xff, 0xff]),
  };

  Ok(out)
}
