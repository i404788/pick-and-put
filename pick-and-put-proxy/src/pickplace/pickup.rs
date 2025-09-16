#![allow(non_snake_case)]

use std::time::Duration;

use feox_db::Table;
use protocol::neoden_k1830::move_nozzle::AirMode::Suck;
use tokio::time::sleep;

use crate::{
  database::{self, Feeder, PickupParams},
  feeder::{FeederAction, get_feederman},
  head::{self, Align, move_wait},
  math::{TransformXYZC, Vec3},
  nozzle::get_nozzleman,
};

#[derive(Debug, Clone, serde::Deserialize, serde::Serialize)]
#[serde(tag = "from")]
#[qubit::ts]
pub enum PickUpFrom {
  Feeder {
    #[ts(as = "String")]
    feeder_id: ulid::Ulid,
    /// The `FeederParams` to use when picking up
    params: PickupParams,
  },
  Place {
    x: f32,
    y: f32,
    z: Option<f32>,
    rotation: Option<f32>,
  },
  Tray {
    #[ts(as = "String")]
    trayId: ulid::Ulid,
    slotNr: u32,
    startX: f32,
    startY: f32,
    params: PickupParams,
  },
}

const PICKUP_Z: f32 = -5.0;

impl PickUpFrom {
  /// Returns if anything was actuated
  async fn actuate(&self, action: FeederAction) -> crate::Result<bool> {
    match self {
      PickUpFrom::Feeder { feeder_id, params } => {
        let table = Table::<Feeder>::new();
        let feeder = table.get_one(*feeder_id)?;
        let feeder = feeder.unarchived()?;

        match feeder.behaviour {
          database::Behaviour::FeederMan(id) => {
            let feederman_mutex = get_feederman().await;
            let mut feederman = feederman_mutex.lock().await;

            match action {
              FeederAction::Open => feederman.open_one(id as usize).await?,
              FeederAction::Close => feederman.close_one(id as usize).await?,
            }
            return Ok(true);
          }
          _ => {}
        }
      }
      _ => {}
    };

    Ok(false)
  }

  fn coords(&self) -> crate::Result<TransformXYZC> {
    let result = match self {
      PickUpFrom::Feeder { feeder_id, params } => {
        let table = Table::<Feeder>::new();
        let feeder = table.get_one(*feeder_id)?;
        let feeder = feeder.unarchived()?;
        let params = params.clone();
        // let (x, y) = Position::Feeder(*feeder_id).into_xy()?;

        // TODO: convert component params to TransformXYZC
        let pickup_transform = if let Some(offset) = params.offset {
          feeder.origin.add_child(&offset)
        } else {
          feeder.origin
        };

        pickup_transform
      }

      PickUpFrom::Place { x, y, z, rotation } => TransformXYZC {
        position: Vec3::new(*x, *y, z.unwrap_or(PICKUP_Z)),
        c: rotation.unwrap_or(0.),
      },

      PickUpFrom::Tray {
        trayId,
        slotNr,
        startX,
        startY,
        params,
      } => {
        let params = params.clone();
        let table = Table::<database::Tray>::new();

        let tray = table.get_one(ulid::Ulid::from(*trayId))?;
        let tray = tray.unarchived()?;

        let slotY = slotNr % tray.slot_count_y;
        let slotX = (slotNr - slotY) / tray.slot_count_y;

        let x = startX + slotX as f32 * tray.slot_delta_x;
        let y = startY + slotY as f32 * tray.slot_delta_y;
        let z = PICKUP_Z + tray.offset_z.unwrap_or(0.);

        let tray_origin = TransformXYZC {
          position: Vec3::new(x, y, z),
          c: 0.,
        };

        if let Some(offset) = params.offset {
          tray_origin.add_child(&offset)
        } else {
          tray_origin
        }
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

  let nozzle_transform = args.from.coords()?;

  if args.from.actuate(FeederAction::Open).await? {
    sleep(Duration::from_millis(50)).await;
  }

  let nozzleman = get_nozzleman().await;
  nozzleman
    .rotate_nozzle(nzid, nozzle_transform.c, None, None)
    .await?;
  nozzleman.wait_for_idle().await?;

  move_wait(head::HeadMoveTo {
    x: nozzle_transform.position.x,
    y: nozzle_transform.position.y,
    align: Align::Nozzle(nzid),
    speed: Some(500. * speed_prec),
    acceleration: Some(500. * speed_prec),
  })
  .await?;

  nozzleman
    .move_nozzle(nzid, nozzle_transform.position.z as f32 / 100., None, None)
    .await?;
  nozzleman.wait_for_idle().await?;
  nozzleman.set_air_control(nzid, Suck).await?;
  sleep(Duration::from_millis(50)).await;

  nozzleman.move_nozzle(nzid, 20., None, None).await?;
  // FIXME: this rotation is unecessary in theory
  nozzleman.rotate_nozzle(nzid, 0., None, None).await?;
  nozzleman.wait_for_idle().await?;

  if args.from.actuate(FeederAction::Close).await? {
    // FIXME: this sleep is not always needed
    sleep(Duration::from_millis(75)).await;
  }

  Ok(())
}
