use pick_and_put_lib::{
  PnpError,
  requests::{FeederAction, FeederActionType},
};

use crate::{PacketBuilder, ensure, neoden5_id, udp::get_udp_socket};

pub async fn feeder_action(cmd: &FeederAction) -> Result<(), PnpError> {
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
  let buf = get_feeder_buff(cmd).await?;
  socket.send_to(addr, &buf).await?;

  Ok(())

  // let resp = socket.recv_timeout(TIMEOUT).await?;
}

async fn get_feeder_buff(cmd: &FeederAction) -> Result<[u8; 36], PnpError> {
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
  bytes[offset as usize] = match cmd.action {
    FeederActionType::Open => 1,
    FeederActionType::Close => 255,
  };

  out.extend(&bytes);

  Ok(out.build())
}
