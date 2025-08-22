#![allow(non_snake_case)]

use std::time::Duration;

use tokio::time::sleep;

use crate::{
  database::{self, DatabaseEntryDb, PickupParams},
  feeder, head, nozzle,
  position::Position,
};

use super::NozzlePosition;

#[derive(Debug, Clone, serde::Deserialize, serde::Serialize)]
#[serde(tag = "from")]
#[qubit::ts]
pub enum PickUpFrom {
  Feeder {
    feeder_id: u8,
    /// The `FeederParams` to use when picking up
    params: Option<PickupParams>,
  },
  Place {
    x: f32,
    y: f32,
    z: Option<i16>,
    rotation: Option<f32>,
  },
  Tray {
    trayId: uuid::Uuid,
    slotNr: u32,
    startX: f32,
    startY: f32,
    params: Option<PickupParams>,
  },
}

const PICKUP_Z: i16 = -50;

impl PickUpFrom {
  fn coords(&self) -> crate::Result<NozzlePosition> {
    let result: NozzlePosition = match self {
      PickUpFrom::Feeder { feeder_id, params } => {
        let params = params.unwrap_or_default();
        let (x, y) = Position::Feeder(*feeder_id).into_xy()?;

        NozzlePosition::new(x, y, PICKUP_Z + params.offset_z.unwrap_or(0)).with_params(
          if feeder_id > &33 {
            params.into_reverse()
          } else {
            params
          },
        )
      }

      PickUpFrom::Place { x, y, z, rotation } => {
        let z = z.unwrap_or(z.unwrap_or(PICKUP_Z));
        NozzlePosition::new(*x, *y, z).with_rotation(rotation.unwrap_or(0.0))
      }

      PickUpFrom::Tray {
        trayId,
        slotNr,
        startX,
        startY,
        params,
      } => {
        let params = params.unwrap_or_default();
        let tray = database::tray::Tray::db_get(trayId)?;

        let slotY = slotNr % tray.slot_count_y;
        let slotX = (slotNr - slotY) / tray.slot_count_y;

        let x = startX + slotX as f32 * tray.slot_delta_x;
        let y = startY + slotY as f32 * tray.slot_delta_y;
        let z = PICKUP_Z + tray.offset_z.unwrap_or(0);
        NozzlePosition::new(x, y, z).with_params(params)
      }
    };

    Ok(result)
  }
}

#[derive(Debug, Clone, serde::Deserialize, serde::Serialize)]
#[qubit::ts(rename_all = "camelCase", optional_fields)]
pub struct Pickup {
  pub nozzle_id: u8,

  #[serde(flatten)]
  pub from: PickUpFrom,

  pub speed_prec: Option<f32>,
}

pub async fn pickup(args: &Pickup) -> crate::Result<()> {
  let nzid = args.nozzle_id;
  let speed_prec = args.speed_prec.unwrap_or(1.0);

  let NozzlePosition { x, y, z, rotation } = args.from.coords()?;

  if let PickUpFrom::Feeder { feeder_id, .. } = args.from {
    feeder::feeder_action(feeder_id, feeder::FeederAction::Open).await?;
    sleep(Duration::from_millis(50)).await;
  }

  nozzle::rotate(&nozzle::NozzleRotate::new(nzid, rotation)).await?;
  head::move_and_wait(
    &head::HeadMoveTo::new(x, y, head::Align::Nozzle(nzid)).with_speed_prec(speed_prec),
  )
  .await?;

  nozzle::move_to_wait(&nozzle::NozzleMoveTo::to(nzid, z)).await?;
  nozzle::action(nzid, &nozzle::NozzleAction::SuckStart).await?;
  sleep(Duration::from_millis(50)).await;

  nozzle::move_to_wait(&nozzle::NozzleMoveTo::up(nzid)).await?;
  nozzle::rotate(&nozzle::NozzleRotate::new(nzid, 0.0)).await?;

  if let PickUpFrom::Feeder { feeder_id, .. } = args.from {
    feeder::feeder_action(feeder_id, feeder::FeederAction::Close).await?;
  }

  Ok(())
}
