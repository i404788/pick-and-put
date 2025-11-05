mod nozzle_routes;
mod nozzle_status;
mod nozzles_attached;
mod nozzles_memory;

pub use nozzle_routes::router;
pub use nozzles_attached::*;
use protocol::neoden_k1830::move_nozzle::{AirMode, NozzleMan, NozzleStatusResp};

use std::collections::BTreeMap;

use tokio::{sync::OnceCell, time::sleep};

pub use nozzle_status::*;
pub use nozzles_memory::NozzleMemory;

const NOZZLE_COUNT: u8 = 8;

#[derive(Debug, Clone, Copy, serde::Deserialize, serde::Serialize)]
#[qubit::ts]
pub enum NozzleAction {
  SuckStart,
  SuckStop,
  Blow,
}

#[derive(Debug, Clone, Copy, serde::Deserialize, serde::Serialize)]
#[qubit::ts(optional_fields)]
pub struct NozzleRotate {
  pub id: u8,
  pub degrees: f32,

  pub speed: Option<u16>,
  pub acceleration: Option<u16>,
}

impl NozzleRotate {
  pub const BASE_SPEED: u32 = 500;
  pub const BASE_ACCEL: u32 = 1500;

  pub fn new(id: u8, degrees: f32) -> Self {
    Self {
      id,
      degrees,
      ..Default::default()
    }
  }
  pub fn zero(id: u8) -> Self {
    Self {
      id,
      degrees: 0.0,
      ..Default::default()
    }
  }

  pub fn with_speed_prec(mut self, prec: f32) -> Self {
    let prec = prec.clamp(0.0, 3.0);
    self.speed = Some((Self::BASE_SPEED as f32 * prec) as u16);
    self.acceleration = Some((Self::BASE_ACCEL as f32 * prec) as u16);

    self
  }
}

impl Default for NozzleRotate {
  fn default() -> Self {
    Self {
      id: 1,
      degrees: 0.0,
      speed: None,        // Default 100
      acceleration: None, // Default 100
    }
  }
}

#[derive(Default, Debug, Clone, Copy, serde::Deserialize, serde::Serialize)]
#[qubit::ts(optional_fields)]
pub struct NozzleMoveTo {
  pub id: u8,
  pub position: f32,

  pub speed: Option<u8>,
  pub accel: Option<u8>,
}

impl NozzleMoveTo {
  pub const DOWN_POS: f32 = 0.0;
  pub const UP_POS: f32 = 20.0;

  #[allow(dead_code)]
  pub fn down(id: u8) -> Self {
    Self {
      id,
      position: Self::DOWN_POS,
      ..Default::default()
    }
  }

  pub fn up(id: u8) -> Self {
    Self {
      id,
      position: Self::UP_POS,
      ..Default::default()
    }
  }

  pub fn to(id: u8, position: f32) -> Self {
    Self {
      id,
      position,
      ..Default::default()
    }
  }
}

static NOZZLEMAN: tokio::sync::OnceCell<NozzleMan> = OnceCell::const_new();

pub async fn get_nozzleman() -> &'static NozzleMan {
  NOZZLEMAN.get_or_init(async || NozzleMan::new().await).await
}

pub async fn move_wait(
  nozzle_id: u8,
  mm: f32,
  speed: Option<u8>,
  accel: Option<u8>,
) -> crate::Result<()> {
  #[cfg(feature = "simulate")]
  return Ok(());

  let nozzleman = get_nozzleman().await;
  nozzleman.move_nozzle(nozzle_id, mm, speed, accel).await?;
  nozzleman.wait_for_idle().await?;

  sleep(std::time::Duration::from_millis(50)).await;

  Ok(())
}

pub async fn zero_wait() -> crate::Result<()> {
  #[cfg(feature = "simulate")]
  return Ok(());

  let nozzleman = get_nozzleman().await;
  nozzleman.wait_for_idle().await?;
  nozzleman.zero_nozzles().await?;
  nozzleman.wait_for_idle().await?;

  Ok(())
}

impl From<NozzleAction> for AirMode {
  fn from(value: NozzleAction) -> Self {
    match value {
      NozzleAction::SuckStart => AirMode::Suck,
      NozzleAction::SuckStop => AirMode::Stop,
      NozzleAction::Blow => AirMode::Blow,
    }
  }
}

impl From<NozzleStatusResp> for NozzleStatus {
  fn from(value: NozzleStatusResp) -> Self {
    let mut nozzles = BTreeMap::new();
    for i in 0..8 {
      nozzles.insert(
        (i + 1) as u8,
        NozzlePos {
          target: value.target_pos[i],
          actual: value.actual_pos[i],
        },
      );
    }
    NozzleStatus::new(nozzles)
  }
}
