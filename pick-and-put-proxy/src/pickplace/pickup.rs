#![allow(non_snake_case)]

use std::time::Duration;

use feox_db::Table;
use protocol::neoden_k1830::move_nozzle::AirMode::Suck;
use tokio::time::sleep;

use crate::{
  database::{self, PickupParams},
  feeder::get_feederman,
  head::{self, Align, move_wait},
  nozzle::get_nozzleman,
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
    #[ts(as = "String")]
    trayId: ulid::Ulid,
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
        let params = params.clone().unwrap_or_default();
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
        let params = params.clone().unwrap_or_default();
        let table = Table::<database::Tray>::new();

        let tray = table.get_one(ulid::Ulid::from(*trayId))?;
        let tray = tray.unarchived()?;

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

  let feederman_mutex = get_feederman().await;

  if let PickUpFrom::Feeder { feeder_id, .. } = args.from {
    let mut feederman = feederman_mutex.lock().await;
    feederman.open_one(feeder_id as usize).await?;

    sleep(Duration::from_millis(50)).await;
  }

  let nozzleman = get_nozzleman().await;
  nozzleman.rotate_nozzle(nzid, rotation, None, None).await?;
  nozzleman.wait_for_idle().await?;

  move_wait(head::HeadMoveTo {
    x,
    y,
    align: Align::Nozzle(nzid),
    speed: Some(500. * speed_prec),
    acceleration: Some(500. * speed_prec),
  })
  .await?;

  nozzleman
    .move_nozzle(nzid, z as f32 / 100., None, None)
    .await?;
  nozzleman.wait_for_idle().await?;
  nozzleman.set_air_control(nzid, Suck).await?;
  sleep(Duration::from_millis(50)).await;

  nozzleman.move_nozzle(nzid, 20., None, None).await?;
  // FIXME: this rotation is unecessary in theory
  nozzleman.rotate_nozzle(nzid, 0., None, None).await?;
  nozzleman.wait_for_idle().await?;

  if let PickUpFrom::Feeder { feeder_id, .. } = args.from {
    let mut feederman = feederman_mutex.lock().await;
    feederman.close_one(feeder_id as usize).await?;
    // TODO: this delays is only needed between feeders with same id
    sleep(Duration::from_millis(75)).await;
  }

  Ok(())
}
