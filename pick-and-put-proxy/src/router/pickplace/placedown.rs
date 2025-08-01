use std::time::Duration;

use tokio::time::sleep;

use crate::router::{head, nozzle, position::Position};

#[derive(Debug, Clone, serde::Deserialize, serde::Serialize)]
#[qubit::ts]
pub enum PlacedownTo {
  Place { x: f32, y: f32, z: Option<i16> },
  PlaceNoOffsets { x: f32, y: f32, z: Option<i16> },
  Waste,
}

#[derive(Debug, Clone, serde::Deserialize, serde::Serialize)]
#[qubit::ts(rename_all = "camelCase")]
pub struct PlaceDown {
  pub nozzle_id: u8,

  #[serde(flatten)]
  pub to: PlacedownTo,
}

impl PlacedownTo {
  fn coords(&self) -> crate::Result<(f32, f32, i16)> {
    let z = nozzle::NozzleMoveTo::DOWN_POS;
    match *self {
      Self::Place { x, y, z: given_z } => Ok((x, y, given_z.unwrap_or(z))),

      PlacedownTo::Waste => {
        let (x, y) = Position::Wastebasket.into_xy()?;
        Ok((x, y, z))
      }

      PlacedownTo::PlaceNoOffsets { x, y, z } => todo!(),
    }
  }
}

pub async fn placedown(args: &PlaceDown) -> crate::Result<()> {
  let nzid = args.nozzle_id;
  let (mut x, mut y, z) = args.to.coords()?;

  use crate::router::nozzle::{NozzleMemory, NozzleMemoryState};
  match NozzleMemory::get(nzid).await.state {
    NozzleMemoryState::Component {
      offset_x, offset_y, ..
    } => {
      x += offset_x;
      y += offset_y;
    }
    NozzleMemoryState::SuckingEmpty => {
      log::warn!("Nozzle {nzid} is sucking empty. Failed to pickup?");
    }
    NozzleMemoryState::Idle | NozzleMemoryState::SuckingUnknown => {
      log::warn!("Nozzle {nzid} is idle or sucking unknown. Placing down without offset.");
    }
  }

  head::move_and_wait(head::HeadMoveTo::new(x, y, head::Align::Nozzle(nzid))).await?;

  if matches!(args.to, PlacedownTo::Waste) {
    nozzle::action(nzid, &nozzle::NozzleAction::Blow).await?;
  } else {
    nozzle::move_to_wait(&nozzle::NozzleMoveTo::to(nzid, z)).await?;
    nozzle::action(nzid, &nozzle::NozzleAction::SuckStop).await?;
    sleep(Duration::from_millis(100)).await;
    nozzle::move_to_wait(&nozzle::NozzleMoveTo::up(nzid)).await?;
  }

  Ok(())
}
