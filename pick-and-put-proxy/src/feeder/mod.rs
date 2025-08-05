mod components_in_feeders;
mod feeder_routes;

pub mod routes {
  pub use super::feeder_routes::*;
}

use crate::{PacketBuilder, PnpError, ensure, seq, udp::get_udp_socket};

pub use components_in_feeders::*;

#[qubit::ts]
#[derive(Debug, Clone, Copy, serde::Deserialize, serde::Serialize)]
pub enum FeederAction {
  Open,
  Close,
}

pub async fn feeder_action(id: u8, action: FeederAction) -> crate::Result<()> {
  ensure!(ARG, (1..=66).contains(&id), "ID must be in 1-66: {id}",);

  let port = match id {
    1..=33 => 8033,
    34..=66 => 8034,
    _ => unreachable!(),
  };

  let addr = match id {
    1..=33 => format!("192.168.1.33:{port}"),
    34..=66 => format!("192.168.1.34:{port}"),
    _ => unreachable!(),
  };

  let socket = get_udp_socket(port);

  let buf = {
    let mut out = PacketBuilder::<36>::new();
    out.push(seq());
    out.push(0x1);

    let feeder_id = id;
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
    bytes[offset as usize] = match action {
      FeederAction::Open => 1,
      FeederAction::Close => 255,
    };

    out.extend(&bytes);
    out.build()
  };

  socket.send_to(addr, &buf).await?;

  Ok(())
}
