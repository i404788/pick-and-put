use std::time::Duration;

use log::debug;
use pick_and_put_lib::{PnpError, messages::PositionMsg};

use crate::{PacketBuilder, ensure, neoden5_id, udp::get_udp_socket};

const UDP_T: Duration = Duration::from_millis(15);

const ADDR: &str = "192.168.1.32:8032";
const PORT: u16 = 8032;

pub async fn move_to_fast(x: f32, y: f32) -> Result<PositionMsg, PnpError> {
  move_to(x, y, 150.0, 1500.0).await
}

pub async fn wait_until_pos(x: f32, y: f32) -> Result<PositionMsg, PnpError> {
  loop {
    let msg = get_position().await?;

    if msg.current_x < x - 0.1 || msg.current_x > x + 0.1 {
      continue;
    }

    if msg.current_y < y - 0.1 || msg.current_y > y + 0.1 {
      continue;
    }

    debug!("Reached position: {}, {}", msg.current_x, msg.current_y);
    return Ok(msg);
  }
}

pub async fn move_to(
  x: f32,
  y: f32,
  speed: f32,
  acceleration: f32,
) -> Result<PositionMsg, PnpError> {
  let udp = get_udp_socket(PORT);

  ensure!(ARG, y >= 0.0, "Y must be non-negative");
  ensure!(ARG, y <= 525.0, "Y must be no more than 525.0");
  ensure!(ARG, x >= 0.0, "X must be non-negative");
  ensure!(ARG, x <= 615.0, "X must be no more than 615.0");

  let id = neoden5_id().await;
  let cmd = get_move_cmd(id, x, y, speed, acceleration);

  udp.send_to(&cmd, ADDR).await?;
  debug!("Sent move command: {x}:{y} (sp: {speed}) (acc: {acceleration})");

  let mut buff = [0u8; 1024];
  let size = udp.recv_buff_timeout(&mut buff, UDP_T).await?;
  debug!("Received move response: {size:?} bytes");

  parse_move_resp(&buff[..size])
}

pub async fn get_position() -> Result<PositionMsg, PnpError> {
  let udp = get_udp_socket(PORT);

  let id = neoden5_id().await;
  let cmd = [id, 0];

  udp.send_to(&cmd, ADDR).await?;

  let mut buff = [0u8; 1024];
  let size = udp.recv_buff_timeout(&mut buff, UDP_T).await?;
  debug!("Received get pos response: {size:?} bytes");

  parse_move_resp(&buff[..size])
}

pub async fn initialize() -> Result<PositionMsg, PnpError> {
  let udp = get_udp_socket(PORT);

  let id = neoden5_id().await;
  let cmd = [id, 7, 00, 1, 00, 00];

  udp.send_to(&cmd, ADDR).await?;

  let mut buff = [0u8; 1024];
  let size = udp.recv_buff_timeout(&mut buff, UDP_T).await?;
  debug!("Received init response: {size:?} bytes");

  parse_move_resp(&buff[..size])
}

fn parse_move_resp(bytes: &[u8]) -> Result<PositionMsg, PnpError> {
  ensure!(bytes[0] == 0x0, "Invalid response header: {}", bytes[0]);
  // let _a = u8::from_le_bytes([bytes[0]]); // does not change
  // let _b = u8::from_le_bytes([bytes[1]]); // 1,2 value
  // let _c = u8::from_le_bytes([bytes[2]]); // around 20
  // let _d = u8::from_le_bytes([bytes[3]]); // around 20
  // let _e = u8::from_le_bytes([bytes[4]]); // always 0

  let target_x = f32::from_le_bytes(bytes[8..12].try_into().unwrap());
  let current_x = f32::from_le_bytes(bytes[12..16].try_into().unwrap());

  let target_y = f32::from_le_bytes(bytes[20..24].try_into().unwrap());
  let current_y = f32::from_le_bytes(bytes[24..28].try_into().unwrap());

  let _unknown = f32::from_le_bytes(bytes[28..32].try_into().unwrap());
  let _unknown = f32::from_le_bytes(bytes[32..36].try_into().unwrap());

  Ok(PositionMsg {
    target_x,
    current_x,
    target_y,
    current_y,
  })
}

fn get_move_cmd(id: u8, x: f32, y: f32, speed: f32, acceleration: f32) -> [u8; 29] {
  let mut out: PacketBuilder<29> = PacketBuilder::new();

  out.push(id);
  out.push(4u8);
  out.push(1u8);
  out.push(1u8);
  out.push(0u8);

  out.extend(&x.clamp(0.0, 525.0).to_le_bytes());
  out.extend(&y.clamp(0.0, 615.0).to_le_bytes());
  out.extend(&speed.to_le_bytes()); // Speed x
  out.extend(&speed.to_le_bytes()); // Speed y
  out.extend(&acceleration.to_le_bytes()); // Acceleration x
  out.extend(&acceleration.to_le_bytes()); // Acceleration y

  out.build()
}
