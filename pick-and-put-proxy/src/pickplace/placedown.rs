use std::time::Duration;

use protocol::neoden_k1830::move_nozzle::AirMode::{Blow, Stop};
use tokio::time::sleep;

use crate::{
  head::{self, Align, move_wait},
  nozzle::get_nozzleman,
  position::Position,
};

use super::NozzlePosition;

#[derive(Debug, Clone, Copy, serde::Deserialize, serde::Serialize)]
#[serde(tag = "to")]
#[qubit::ts]
pub enum PlacedownTo {
  Place {
    x: f32,
    y: f32,
    z: Option<f32>,
    rotation: Option<f32>,
  },
  Waste,
}

#[derive(Debug, Clone, Copy, serde::Deserialize, serde::Serialize)]
#[qubit::ts(rename_all = "camelCase")]
pub struct PlaceDown {
  pub nozzle_id: u8,

  #[serde(flatten)]
  pub to: PlacedownTo,

  pub speed_prec: Option<f32>,
}

impl PlacedownTo {
  fn coords(&self) -> crate::Result<NozzlePosition> {
    let z = 10.0;
    match *self {
      Self::Place {
        x,
        y,
        z: given_z,
        rotation,
      } => Ok(NozzlePosition {
        x,
        y,
        z: given_z.unwrap_or(z),
        rotation: rotation.unwrap_or(0.0),
      }),

      PlacedownTo::Waste => {
        let (x, y) = Position::Wastebasket.into_xy()?;
        Ok(NozzlePosition {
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
  #[cfg(feature = "simulate")]
  return Ok(());

  let nzid = args.nozzle_id;
  let loc = args.to.coords()?;
  let speed_prec = args.speed_prec.unwrap_or(1.0);
  let nozzleman = get_nozzleman().await;

  move_wait(head::HeadMoveTo {
    x: loc.x,
    y: loc.y,
    align: Align::Nozzle(nzid),
    speed: Some(500. * speed_prec),
    acceleration: Some(500. * speed_prec),
  })
  .await?;

  if matches!(args.to, PlacedownTo::Waste) {
    nozzleman.set_air_control(nzid, Blow).await?;
  } else {
    if loc.rotation != 0.0 {
      // FIXME: this should probably be batched (all nozzles rotating at the same time)
      // Rotation is done when nozzles have been scanned.
      // So they kind of are if implemented with scan all nozzles
      nozzleman
        .rotate_nozzle(nzid, loc.rotation, None, None)
        .await?;

      nozzleman.wait_for_idle().await?;
    }

    nozzleman
      .move_nozzle(nzid, loc.z as f32 / 100., None, None)
      .await?;
    nozzleman.wait_for_idle().await?;

    // Release Item
    nozzleman.set_air_control(nzid, Blow).await?;
    nozzleman.wait_for_idle().await?;
    sleep(Duration::from_millis(20)).await;

    nozzleman.set_air_control(nzid, Stop).await?;
    nozzleman.move_nozzle(nzid, 20., None, None).await?;
  }
  nozzleman.rotate_nozzle(nzid, 0., None, None).await?;
  nozzleman.wait_for_idle().await?;

  Ok(())
}
