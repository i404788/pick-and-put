use std::{collections::BTreeMap, time::Duration};

use pick_and_put_lib::{
  PnpError,
  messages::{NozzlePos, NozzleStatus},
  requests::{NozzleAction, NozzleActionType, NozzleMoveTo, NozzleRotate},
};
use tokio::time::sleep;

use crate::{PacketBuilder, ensure, neoden5_id, seq, udp::get_udp_socket};

const PORT: u16 = 8031;
const ADDR: &str = "192.168.1.31:8031";

pub async fn action(cmd: &NozzleAction) -> Result<NozzleStatus, PnpError> {
  let cmd = get_nozzle_buf(cmd).await?;
  let socket = get_udp_socket(PORT);

  let resp = socket.send_recv(ADDR, &cmd).await?;
  // TODO: Do something with the response

  nozzle_status_from_bytes(&resp)
}

pub async fn move_to(args: &NozzleMoveTo) -> Result<NozzleStatus, PnpError> {
  let socket = get_udp_socket(PORT);

  let cmd = get_nozzle_to_cmd(args);
  let resp = socket.send_recv(ADDR, &cmd).await?;

  nozzle_status_from_bytes(&resp)
}

pub async fn get_status() -> Result<NozzleStatus, PnpError> {
  let socket = get_udp_socket(PORT);

  let cmd = [seq(), 0x01, 0x0, 0x0, 0x0];
  let resp = socket.send_recv(ADDR, &cmd).await?;

  nozzle_status_from_bytes(&resp)
}

pub async fn move_to_wait(args: &NozzleMoveTo) -> Result<NozzleStatus, PnpError> {
  move_to(args).await?;

  loop {
    println!("loop");
    let pos = get_status().await?;
    let nozzle = pos.get_nozzle(args.id);
    dbg!(&nozzle);

    if nozzle.actual >= args.position - 10 && nozzle.actual <= args.position + 10 {
      break Ok(pos);
    }

    sleep(Duration::from_millis(300)).await;
  }
}

pub async fn rotate(args: &NozzleRotate) -> Result<NozzleStatus, PnpError> {
  ensure!(
    ARG,
    args.id > 0 && args.id <= 8,
    "Nozzle ID must be 1-8, got: {}",
    args.id
  );

  ensure!(
    ARG,
    args.degrees >= -360.0 && args.degrees <= 360.0,
    "Degrees must be between -360 and 360"
  );

  let cmd = {
    let mut out = PacketBuilder::<35>::new();
    out.push_seq();
    out.push(0x06);

    let id = (0x10 - args.id) as u64;
    out.extend(&id.to_le_bytes());

    // WHAT are these?
    out.extend(&203u64.to_le_bytes());
    out.extend(&14u64.to_le_bytes());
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

pub async fn initialize() -> Result<(), PnpError> {
  let socket = get_udp_socket(PORT);

  for id in 1..=8 {
    let cmd = get_nozzle_to_cmd(&NozzleMoveTo::to(id, 3600));
    socket.send_to(ADDR, &cmd).await?;
    sleep(Duration::from_millis(50)).await;
  }

  socket.send_recv(ADDR, &[seq(), 0x04]).await?;

  Ok(())
}

async fn get_nozzle_buf(args: &NozzleAction) -> Result<Vec<u8>, PnpError> {
  let mut out = Vec::with_capacity(16);
  out.push(neoden5_id().await);
  let id = args.id;

  ensure!(ARG, id > 0 && id <= 8, "Nozzle ID must be 1-8, got: {id}");

  match args.action {
    NozzleActionType::SuckStart => {
      out.push(0x03);
      out.push(id - 1);
      out.push(0xff);
      out.push(0x05);
    }
    NozzleActionType::SuckStop => {
      out.push(0x03);
      out.push(id - 1);
      out.push(0x00);
      out.push(0x05);
    }

    NozzleActionType::Blow => {
      out.push(0x03);
      out.push(id - 1);
      out.push(0x01);
      out.push(0x05);
    }
  };

  Ok(out)
}

fn nozzle_status_from_bytes(bytes: &[u8]) -> Result<NozzleStatus, PnpError> {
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

fn new_pos_from(bytes: &[u8], target: usize, actual: usize) -> Result<NozzlePos, PnpError> {
  let target = i16::from_le_bytes([bytes[target], bytes[target + 1]]);
  let actual = i16::from_le_bytes([bytes[actual], bytes[actual + 1]]);

  Ok(NozzlePos { target, actual })
}

fn get_nozzle_to_cmd(args: &NozzleMoveTo) -> [u8; 35] {
  let mut out = PacketBuilder::<35>::new();

  out.push(seq());
  out.push(0x06);
  out.extend(&(args.id as u64).to_le_bytes());

  out.extend(&(args.speed as u64).to_le_bytes());
  // Possibly speed?
  out.extend(&0u64.to_le_bytes());
  // Padding maybe?
  out.push(0x0);
  out.extend(&(args.position as i64).clamp(-800i64, 2600i64).to_le_bytes());

  out.build()
}
