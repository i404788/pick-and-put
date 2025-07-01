use std::time::Duration;

use pick_and_put_lib::{PnpError, requests::Feeder};

use crate::{PacketBuilder, ensure, neoden5_id, udp::get_udp_socket};

const TIMEOUT: Duration = Duration::from_millis(15);

pub async fn feeder_execute(cmd: &Feeder) -> Result<(), PnpError> {
  ensure!(
    ARG,
    cmd.get_id() > 0 && cmd.get_id() <= 66,
    "Feeder ID must be between 1 and 66, got: {}",
    cmd.get_id()
  );

  let port = match cmd.get_id() {
    1..=33 => 8033,
    34..=66 => 8034,
    _ => unreachable!(),
  };

  let addr = match cmd.get_id() {
    1..=33 => format!("192.168.1.33:{port}"),
    34..=66 => format!("192.168.1.34:{port}"),
    _ => unreachable!(),
  };

  let socket = get_udp_socket(port);
  let buf = get_nozzle_buf(cmd).await?;
  socket.send_to(&buf, addr).await?;

  Ok(())

  // let resp = socket.recv_timeout(TIMEOUT).await?;
}

async fn get_nozzle_buf(cmd: &Feeder) -> Result<[u8; 36], PnpError> {
  let mut out = PacketBuilder::<36>::new();
  out.push(neoden5_id().await);
  out.push(0x1);

  let feeder_id = cmd.get_id();
  let offset = match feeder_id {
    1..=33 => feeder_id - 1,
    34..=66 => 67 - feeder_id,
    id => {
      return Err(PnpError::BadRequest(format!(
        "Feeder ID must be between 1 and 66, got: {id}",
      )));
    }
  };

  let mut bytes = [0u8; 34];
  bytes[offset as usize] = match cmd {
    Feeder::Open { .. } => 1,
    Feeder::Close { .. } => 255,
  };

  out.extend(&bytes);

  Ok(out.build())
}
