use std::time::Duration;

use tokio::time::sleep;

use crate::{head, nozzle, position::Position};

#[derive(Debug, Clone, Copy, serde::Deserialize, serde::Serialize)]
#[serde(tag = "to")]
#[qubit::ts]
pub enum PlacedownTo {
  Place {
    x: f32,
    y: f32,
    z: Option<i16>,
    rotation: Option<f32>,
  },
  Waste,
}

impl PlacedownTo {
  pub fn with_matrix(mut self, matrix: &nalgebra::Matrix3<f32>) -> Self {
    match &mut self {
      PlacedownTo::Place { x, y, rotation, .. } => {
        let point = nalgebra::Point2::new(*x, *y);
        let transformed = matrix.transform_point(&point);
        *x = transformed.x;
        *y = transformed.y;

        let start_rotation = rotation.get_or_insert(0.0);
        *start_rotation += matrix.m21.atan2(matrix.m11).to_degrees();
      }
      PlacedownTo::Waste => {}
    }

    self
  }
}

#[derive(Debug, Clone, Copy, serde::Deserialize, serde::Serialize)]
#[qubit::ts(rename_all = "camelCase")]
pub struct PlaceDown {
  pub nozzle_id: u8,

  #[serde(flatten)]
  pub to: PlacedownTo,
}

impl PlaceDown {
  pub fn with_matrix(mut self, matrix: &nalgebra::Matrix3<f32>) -> Self {
    self.to = self.to.with_matrix(matrix);
    self
  }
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

  head::move_and_wait(&head::HeadMoveTo::new(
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
