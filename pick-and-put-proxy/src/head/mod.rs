mod head_move_to;
mod head_routes;
mod initialize;
mod offsets;

pub use head_routes::router;

pub use head_move_to::*;
pub use initialize::initialize;
use protocol::{
  PnpCommunicationError,
  neoden_k1830::move_xy::{MoveMan, NeodenMoveResp, Waypoint},
};

use std::{fmt::Display, time::Duration};

use log::debug;
use tokio::sync::OnceCell;

use crate::{Notifier, ensure, nozzle::get_nozzleman};

#[qubit::ts]
#[derive(Debug, Clone, Copy, serde::Deserialize, serde::Serialize)]
pub struct HeadPosition {
  pub current_x: f32,
  pub target_x: f32,
  pub current_y: f32,
  pub target_y: f32,
}

impl TryFrom<NeodenMoveResp> for HeadPosition {
  type Error = PnpCommunicationError;

  fn try_from(value: NeodenMoveResp) -> Result<Self, Self::Error> {
    match value {
      NeodenMoveResp::HeadPosition {
        target_x,
        current_x,
        target_y,
        current_y,
        ..
      } => Ok(HeadPosition {
        current_x,
        target_x,
        current_y,
        target_y,
      }),

      NeodenMoveResp::Uninitialized { .. } => Err(PnpCommunicationError::StateError(
        "Got uninitialized head packet for position status",
      ))?,
    }
  }
}

impl Display for HeadPosition {
  fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
    f.debug_struct("Pos")
      .field("x", &self.current_x)
      .field("y", &self.current_y)
      .finish()
  }
}

static MOVEMAN: tokio::sync::OnceCell<MoveMan> = OnceCell::const_new();

pub async fn get_moveman() -> &'static MoveMan {
  MOVEMAN
    .get_or_init(async || MoveMan::new().await.expect("Failed to initialize moveman"))
    .await
}

pub(crate) static POSITION: Notifier<HeadPosition> = Notifier::new();

pub async fn push_position(resp: NeodenMoveResp) -> crate::Result<()> {
  POSITION.send(&HeadPosition::try_from(resp)?).await;
  Ok(())
}

pub fn is_head_xy_ok(x: f32, y: f32, align: &Align) -> crate::Result<bool> {
  let (x, y) = get_aligned_xy(x, y, align)?;
  Ok((0.0..=600.0).contains(&y) && (0.0..=615.0).contains(&x))
}

// Preferred way to move (updates frontend continuously)
pub async fn move_wait(args: HeadMoveTo) -> crate::Result<()> {
  let moveman = get_moveman().await;

  let waypoint = Waypoint::try_from(args)?;
  moveman.move_xy(waypoint).await?;

  // Manual loop to update positions
  loop {
    let status = moveman.status().await?;
    if status.is_idle()? {
      push_position(status).await?;
      break;
    }

    push_position(status).await?;
    tokio::time::sleep(Duration::from_millis(25)).await;
  }
  Ok(())
}

pub async fn move_to(args: &HeadMoveTo) -> crate::Result<()> {
  let HeadMoveTo {
    acceleration,
    speed,
    x,
    y,
    align,
  } = *args;

  let moveman = get_moveman().await;

  let (x, y) = get_aligned_xy(x, y, &align)?;

  ensure!(ARG, y >= 0.0, "Y must be non-negative (got: {y})");
  ensure!(ARG, y <= 600.0, "Y must be no more than 600.0 (got {y})");
  ensure!(ARG, x >= 0.0, "X must be non-negative (got: {x})");
  ensure!(ARG, x <= 615.0, "X must be no more than 615.0 (got {x})");

  let nozzleman = get_nozzleman().await;
  nozzleman.zero_nozzles().await?;

  let mut target = Waypoint::new(x, y);
  if let Some(speed) = speed {
    target = target.with_speed(speed);
  }

  if let Some(accel) = acceleration {
    target = target.with_accel(accel);
  }

  debug!("Sending move command: {target:?}");
  push_position(moveman.move_xy(target).await?).await?;

  Ok(())
}

pub fn get_aligned_xy(x: f32, y: f32, align: &Align) -> crate::Result<(f32, f32)> {
  use offsets::{CAMERA_LEFT_OFFSET as LEFT, CAMERA_RIGHT_OFFSET as RIGHT};

  match align {
    Align::Center => Ok((x, y)),
    Align::CamLeft => Ok((x - LEFT.0, y - LEFT.1)),
    Align::CamRight => Ok((x - RIGHT.0, y - RIGHT.1)),
    Align::Nozzle(id) => offsets::nozzle_offset_xy(x, y, *id),
  }
}
