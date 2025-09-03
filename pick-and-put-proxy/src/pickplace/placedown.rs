use std::time::Duration;

use tokio::time::sleep;

use crate::{head, nozzle, position::Position};

use super::NozzlePosition;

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
    let z = 100;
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
  let nzid = args.nozzle_id;
  let loc = args.to.coords()?;
  let speed_prec = args.speed_prec.unwrap_or(1.0);

  head::move_and_wait(
    &head::HeadMoveTo::new(loc.x, loc.y, head::Align::Nozzle(nzid)).with_speed_prec(speed_prec),
  )
  .await?;

  if matches!(args.to, PlacedownTo::Waste) {
    nozzle::action(nzid, &nozzle::NozzleAction::Blow).await?;
  } else {
    if loc.rotation != 0.0 {
      nozzle::rotate(&nozzle::NozzleRotate::new(nzid, loc.rotation).with_speed_prec(3.0)).await?;
      sleep(Duration::from_millis((loc.rotation * 2.0).abs() as u64)).await;
    }

    nozzle::move_to_wait(&nozzle::NozzleMoveTo::to(nzid, loc.z)).await?;
    sleep(Duration::from_millis(3000)).await;

    nozzle::action(nzid, &nozzle::NozzleAction::Blow).await?;
    sleep(Duration::from_millis(100)).await;
    nozzle::move_to_wait(&nozzle::NozzleMoveTo::up(nzid)).await?;

    if loc.rotation != 0.0 {
      nozzle::rotate(&nozzle::NozzleRotate::new(nzid, 0.0).with_speed_prec(3.0)).await?;
      sleep(Duration::from_millis((loc.rotation * 2.0).abs() as u64)).await;
    }
  }

  Ok(())
}
