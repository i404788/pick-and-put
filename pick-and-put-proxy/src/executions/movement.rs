use std::time::Duration;

use log::{debug, info};
use pick_and_put_lib::{PnpError, messages::HeadPosition, requests::HeadAlign};
use tokio::time::sleep;

use crate::{
  PacketBuilder, SimpleWs, ensure, executions::camera, seq, udp::get_udp_socket,
  vision::find_fiducial_zero,
};

const ADDR: &str = "192.168.1.32:8032";
const PORT: u16 = 8032;

pub async fn move_to_fast_wait(
  x: f32,
  y: f32,
  align: HeadAlign,
  mut ws: Option<&mut SimpleWs<'_>>,
) -> Result<HeadPosition, PnpError> {
  let pos = move_to(x, y, 400.0, 1500.0, align).await?;
  if let Some(ref mut ws) = ws {
    let _ = ws.send_all(pos).await;
  }

  wait_until_position(x, y, align, ws).await
}

pub async fn wait_until_position(
  x: f32,
  y: f32,
  align: HeadAlign,
  mut ws: Option<&mut SimpleWs<'_>>,
) -> Result<HeadPosition, PnpError> {
  let x = get_aligned_x(x, &align)?;
  loop {
    sleep(Duration::from_millis(100)).await;
    let pos = get_position().await?;

    if let Some(ref mut ws) = ws {
      let _ = ws.send_all(pos).await;
    }

    debug!("Waiting for pos {x}:{y}: {pos}");
    if pos.current_x >= x - 4.0
      && pos.current_x <= x + 4.0
      && pos.current_y >= y - 4.0
      && pos.current_y <= y + 4.0
    {
      debug!("Reached position: {}, {}", pos.current_x, pos.current_y);
      sleep(Duration::from_millis(100)).await;
      return Ok(pos);
    }
  }
}

pub async fn move_to(
  x: f32,
  y: f32,
  speed: f32,
  acceleration: f32,
  align: HeadAlign,
) -> Result<HeadPosition, PnpError> {
  let udp = get_udp_socket(PORT);

  let x = get_aligned_x(x, &align)?;
  ensure!(ARG, y >= 0.0, "Y must be non-negative");
  ensure!(ARG, y <= 525.0, "Y must be no more than 525.0");
  ensure!(ARG, x >= 0.0, "X must be non-negative");
  ensure!(ARG, x <= 615.0, "X must be no more than 615.0");

  let cmd = get_move_cmd(seq(), x, y, speed, acceleration);

  udp.send_to(ADDR, &cmd).await?;
  debug!("Sent move command: {x}:{y} (sp: {speed}) (acc: {acceleration})");

  let mut buff = [0u8; 1024];
  let size = udp.recv_buff(&mut buff).await?;
  debug!("Received move response: {size:?} bytes");

  parse_move_resp(&buff[..size])
}

pub async fn get_position() -> Result<HeadPosition, PnpError> {
  let udp = get_udp_socket(PORT);

  let id = seq();
  let cmd = [id, 0];

  udp.send_to(ADDR, &cmd).await?;

  let mut buff = [0u8; 1024];
  let size = udp.recv_buff(&mut buff).await?;
  debug!("Received get pos response: {size:?} bytes");

  parse_move_resp(&buff[..size])
}

// TODO: Discouraged to use
async fn wait_until_still() -> Result<HeadPosition, PnpError> {
  let msg = get_position().await?;
  let mut last_x = msg.current_x;
  let mut last_y = msg.current_y;
  dbg!("Moving start", last_x, last_y);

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

pub async fn initialize() -> Result<(), PnpError> {
  let udp = get_udp_socket(PORT);

  let _buff = udp.send_recv(ADDR, &[seq(), 0x64]).await?;
  udp.send_recv(ADDR, &[seq(), 0x07, 0, 1, 0, 0]).await?;

  let pos = get_position().await?;
  info!("Movement not yet initialized. Moving to zero");

  // Reset the entire arm to 0; 0
  udp.send_to(ADDR, &[seq(), 0x02]).await?;
  sleep(Duration::from_millis(100)).await;
  wait_until_still().await?;

  // Where we expected the fiducial to be
  let mut expected_x = 34.0;
  let mut expected_y = 518.0;

  info!("Searching for zero fiducial");
  loop {
    move_to(expected_x, expected_y, 150.0, 1500.0, HeadAlign::Center).await?;

    wait_until_position(expected_x, expected_y, HeadAlign::Center, None).await?;

    use pick_and_put_lib::requests::{CameraCapture, CameraSide};
    let image = camera::capture_image(&CameraCapture::flash(CameraSide::Left)).await?;

    let resp = find_fiducial_zero(image.try_into()?)?;

    dbg!(&resp);
    if let Some(resp) = &resp
      && resp.x.abs() < 0.1
      && resp.y.abs() < 0.1
    {
      info!("Found fiducial at {expected_x}; {expected_y}");
      break;
    }

    expected_x += resp.as_ref().map_or(2.0, |r| r.x);
    expected_y += resp.as_ref().map_or(-2.0, |r| r.y);
  }

  let cmd = get_overwrite_position_cmd(seq(), 34.0, 518.0);
  udp.send_to(ADDR, &cmd).await?;

  info!("Movement initialized");
  Ok(())
}

fn get_aligned_x(x: f32, align: &HeadAlign) -> Result<f32, PnpError> {
  use crate::offsets;
  match align {
    pick_and_put_lib::requests::HeadAlign::Center => Ok(x),
    pick_and_put_lib::requests::HeadAlign::CamLeft => Ok(x - offsets::CAMERA_LEFT_OFFSET_X),
    pick_and_put_lib::requests::HeadAlign::CamRight => Ok(x - offsets::CAMERA_RIGHT_OFFSET_X),
    pick_and_put_lib::requests::HeadAlign::Nozzle(id) => offsets::nozzle_offset_x(x, *id),
  }
}

fn parse_move_resp(bytes: &[u8]) -> Result<HeadPosition, PnpError> {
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

  Ok(HeadPosition {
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

/// This command tells the machine where it currently resides.
fn get_overwrite_position_cmd(id: u8, x: f32, y: f32) -> [u8; 13] {
  let mut out: PacketBuilder<13> = PacketBuilder::new();

  out.push(id);
  out.push(0x03);

  out.push(0x01);
  out.push(0x01);
  out.push(0x00);

  out.extend(&x.to_le_bytes());
  out.extend(&y.to_le_bytes());

  out.build()
}
