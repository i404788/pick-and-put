#![allow(non_snake_case)]

use std::time::Duration;

use feox_db::Table;
use futures::future::try_join3;
use protocol::neoden_k1830::move_nozzle::AirMode::Suck;
use tokio::time::{sleep, sleep_until};

use crate::{
  PnpError,
  active_run::StepCache,
  database::{self, Behaviour, CompDef, Feeder, PickupParams},
  feeder::{FeederAction, get_feederman},
  head::{self, move_wait, move_wait_no_zero},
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
}

const PICKUP_Z: f32 = -5.0;

impl PickUpFrom {
  /// Returns if anything was actuated
  async fn actuate(&self, action: FeederAction, cache: &StepCache) -> crate::Result<bool> {
    if let PickUpFrom::Feeder {
      feeder_id,
      params: _,
    } = self
    {
      let feeder = cache.feeders.get_one(*feeder_id)?;
      let feeder = feeder.unarchived()?;

      if let database::Behaviour::FeederMan { id } = feeder.behaviour {
        let feederman_mutex = get_feederman().await;
        let mut feederman = feederman_mutex.lock().await;

        match action {
          FeederAction::Open => feederman.open_one(id as usize).await?,
          FeederAction::Close => feederman.close_one(id as usize).await?,
        }
        return Ok(true);
      }
    };

    Ok(false)
  }

  fn coords(&self, cache: &StepCache) -> crate::Result<TransformXYZC> {
    let result = match self {
      PickUpFrom::Feeder { feeder_id, params } => {
        let feeder = cache.feeders.get_one(*feeder_id)?;
        let feeder = feeder.unarchived()?;
        let params = params.clone();

        let origin = if let Some(offset) = params.offset {
          feeder.origin.add_child(&offset)
        } else {
          feeder.origin
        };

        // TODO: convert component params to TransformXYZC

        if let Behaviour::Tray {
          tray_id,
          filled_slots,
        } = &feeder.behaviour
        {
          let tray = cache.trays.get_one(*tray_id)?.unarchived()?;

          if let Some(slot) = filled_slots.first().cloned() {
            let slot_y = (slot as f32 / tray.slot_count_x as f32).floor();
            let slot_x = slot as f32 % tray.slot_count_x as f32;

            let offset_x = tray.slot_delta_x / 2.0 + tray.slot_delta_x * slot_x;
            let offset_y = tray.slot_delta_y / 2.0 + tray.slot_delta_y * slot_y;

            origin.add_child(&TransformXYZC::new(offset_x, offset_y, 0f32, 0f32))
          } else {
            todo!("Handle empty tray?")
          }
        } else {
          origin
        }
      }

      PickUpFrom::Place { x, y, z, rotation } => TransformXYZC {
        position: Vec3::new(*x, *y, z.unwrap_or(PICKUP_Z)),
        c: rotation.unwrap_or(0.).to_radians(),
      },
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

pub async fn pickup(
  args: &Pickup,
  cache: &StepCache,
  compdef: Option<&CompDef>,
  last_closetime: Option<tokio::time::Instant>,
) -> crate::Result<()> {
  #[cfg(feature = "simulate")]
  return Ok(());

  let component_size = {
    if let Some(comp_def) = compdef {
      Vec3::new(
        comp_def.size_x.unwrap_or(4.),
        comp_def.size_y.unwrap_or(4.),
        comp_def.size_z.unwrap_or(4.),
      )
    } else {
      Vec3::new(15., 15., 15.)
    }
  };

  let max_tape_forward = component_size.x.max(component_size.y);

  let nozzleman = get_nozzleman().await;
  // Wait for previous operations to finish before moving
  nozzleman.wait_for_idle().await?;

  // Avoid quick close-open action not feeding
  let close_time =
    Duration::from_millis((max_tape_forward * component_size.z.sqrt() * 4.).ceil() as u64);
  if let Some(last_closetime) = last_closetime {
    let rest_until = last_closetime + tokio::time::Duration::from_millis(50) + close_time;
    sleep_until(rest_until).await;
  }

  let nzid = args.nozzle_id;
  let speed_prec = args.speed_prec.unwrap_or(1.0);

  let nozzle_transform = args.from.coords(cache)?;

  // Run non-conflicting operations in parallel
  let min_wait = tokio::time::Instant::now() + tokio::time::Duration::from_millis(100);

  let (actuated, _, __) = try_join3(
    async {
      let mut to_repeat = compdef.and_then(|c| c.feeder_steps).unwrap_or(1);
      let mut actuated = false;
      while to_repeat > 0 {
        actuated = args.from.actuate(FeederAction::Open, cache).await?;
        to_repeat -= 1;
      }

      Ok(actuated)
    },
    async {
      nozzleman
        .rotate_nozzle(
          nzid,
          nozzle_transform.c.to_degrees(),
          Some((speed_prec * 100.).clamp(50., 800.) as u16),
          Some((speed_prec * 75.).clamp(50., 600.) as u16),
        )
        .await?;
      nozzleman.wait_for_idle().await?;
      Ok::<(), PnpError>(())
    },
    move_wait_no_zero(
      head::HeadMoveTo::new_nozzle(
        nozzle_transform.position.x as f64,
        nozzle_transform.position.y as f64,
        nzid,
      )
      .with_speed_prec(speed_prec),
    ),
  )
  .await?;

  if actuated {
    sleep_until(min_wait).await;
  }

  nozzleman
    .move_nozzle(
      nzid,
      nozzle_transform.position.z,
      Some((speed_prec * 10.).clamp(30., 100.) as u8),
      Some((speed_prec * 4.).clamp(5., 20.) as u8),
    )
    .await?;

  nozzleman.wait_for_idle().await?;
  nozzleman.set_air_control(nzid, Suck).await?;

  let mut suck_duration = Duration::from_millis(35);
  suck_duration += Duration::from_millis(
    (component_size.x * component_size.y * component_size.z)
      .sqrt()
      .ceil() as u64,
  );
  sleep(suck_duration).await;

  // TODO(perf): calculating speed here is a bit difficult,
  //   ideally we regulate it by the probability of a decent pickup with some lower/upper bound
  nozzleman
    .move_nozzle(
      nzid,
      20.,
      Some((speed_prec * 10.).clamp(30., 100.) as u8),
      Some((speed_prec * 4.).clamp(5., 20.) as u8),
    )
    .await?;

  let mut open_time = Duration::from_millis(70);
  open_time +=
    Duration::from_millis((component_size.z * 5.).ceil().clamp(0., 100.) as u64).max(close_time);

  sleep(open_time).await; // Cannot rotate while still inside feeder

  // We can assume once it's safe to rotate it's safe to close
  args.from.actuate(FeederAction::Close, cache).await?;

  // We can assume once it's safe to close, it's safe to rotate
  nozzleman.rotate_nozzle(nzid, 0., None, None).await?;

  // SAFETY: once we are out of range of the feeders we do not need to wait for idle
  // nozzleman.wait_for_idle().await?;
  Ok(())
}
