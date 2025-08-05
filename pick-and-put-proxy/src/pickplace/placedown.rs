use std::time::Duration;

use tokio::time::sleep;

use crate::{head, nozzle, position::Position};

#[derive(Debug, Clone, serde::Deserialize, serde::Serialize)]
#[qubit::ts]
pub enum PlacedownTo {
  Place {
    x: f32,
    y: f32,
    z: Option<i16>,
    rotation: Option<f32>,
  },
  PlaceNoOffsets {
    x: f32,
    y: f32,
    z: Option<i16>,
    rotation: Option<f32>,
  },
  Waste,
}

#[derive(Debug, Clone, serde::Deserialize, serde::Serialize)]
#[qubit::ts(rename_all = "camelCase")]
pub struct PlaceDown {
  pub nozzle_id: u8,

  #[serde(flatten)]
  pub to: PlacedownTo,
}

struct PlaceDownLoc {
  x: f32,
  y: f32,
  z: i16,
  rotation: f32,
}

impl PlacedownTo {
  fn coords(&self, offset_x: f32, offset_y: f32) -> crate::Result<PlaceDownLoc> {
    let z = nozzle::NozzleMoveTo::DOWN_POS;
    match *self {
      Self::Place {
        x,
        y,
        z: given_z,
        rotation,
      } => Ok(PlaceDownLoc {
        x: x + offset_x,
        y: y + offset_y,
        z: given_z.unwrap_or(z),
        rotation: rotation.unwrap_or(0.0),
      }),

      Self::PlaceNoOffsets {
        x,
        y,
        z: given_z,
        rotation,
      } => Ok(PlaceDownLoc {
        x: x + offset_x,
        y: y + offset_y,
        z: given_z.unwrap_or(z),
        rotation: rotation.unwrap_or(0.0),
      }),

      PlacedownTo::Waste => {
        let (x, y) = Position::Wastebasket.into_xy()?;
        Ok(PlaceDownLoc {
          x,
          y,
          z,
          rotation: 0.0,
        })
      }
    }
  }
}

pub async fn placedown(args: &PlaceDown) -> crate::Result<()> {
  let nzid = args.nozzle_id;

  use crate::nozzle::{NozzleMemory, NozzleMemoryState};

  let (offset_x, offset_y) = match NozzleMemory::get(nzid).await.state {
    NozzleMemoryState::Component {
      offset_x, offset_y, ..
    } => (offset_x, offset_y),
    NozzleMemoryState::SuckingEmpty => {
      log::warn!("Nozzle {nzid} is sucking empty. Failed to pickup?");
      (0.0, 0.0)
    }
    NozzleMemoryState::Idle | NozzleMemoryState::SuckingUnknown => {
      log::warn!("Nozzle {nzid} is idle or sucking unknown. Placing down without offset.");
      (0.0, 0.0)
    }
  };

  let loc = args.to.coords(offset_x, offset_y)?;

  head::move_and_wait(head::HeadMoveTo::new(
    loc.x,
    loc.y,
    head::Align::Nozzle(nzid),
  ))
  .await?;

  if matches!(args.to, PlacedownTo::Waste) {
    nozzle::action(nzid, &nozzle::NozzleAction::Blow).await?;
  } else {
    if loc.rotation != 0.0 {
      nozzle::rotate(&nozzle::NozzleRotate::new(nzid, loc.rotation)).await?;
      sleep(Duration::from_millis(50)).await;
    }

    nozzle::move_to_wait(&nozzle::NozzleMoveTo::to(nzid, loc.z)).await?;
    nozzle::action(nzid, &nozzle::NozzleAction::SuckStop).await?;
    sleep(Duration::from_millis(100)).await;
    nozzle::move_to_wait(&nozzle::NozzleMoveTo::up(nzid)).await?;
  }

  Ok(())
}
