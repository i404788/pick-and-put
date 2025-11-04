mod head_move_to;
mod head_routes;
mod initialize;
mod nearest_cam;
mod offsets_to_head;

pub use nearest_cam::*;
pub use offsets_to_head::*;

pub use head_routes::router;

pub use head_move_to::*;
pub use initialize::initialize;
use protocol::{
  PnpCommunicationError,
  neoden_k1830::move_xy::{MoveMan, NeodenMoveResp, Waypoint},
};

use std::{fmt::Display, sync::LazyLock, time::Duration};

use tokio::sync::OnceCell;

use crate::{WatchValue, nozzle::get_nozzleman};

pub const NOZZLE_COUNT: usize = 8;

#[qubit::ts]
#[derive(Default, Debug, Clone, Copy, serde::Deserialize, serde::Serialize)]
pub struct HeadPosition {
  pub raw_x: f32,
  pub current_x: f32,
  pub raw_y: f32,
  pub current_y: f32,
}

impl TryFrom<NeodenMoveResp> for HeadPosition {
  type Error = PnpCommunicationError;

  fn try_from(value: NeodenMoveResp) -> Result<Self, Self::Error> {
    match value {
      NeodenMoveResp::HeadPosition {
        current_x,
        raw_x,
        current_y,
        raw_y,
        ..
      } => Ok(HeadPosition {
        // FIXME: presumably these positions should be fixed by calibration
        current_x,
        raw_x,
        current_y,
        raw_y,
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

pub(crate) static POSITION: LazyLock<WatchValue<HeadPosition>> =
  LazyLock::new(|| WatchValue::new(HeadPosition::default()));

pub async fn push_position(resp: NeodenMoveResp) -> crate::Result<()> {
  POSITION.replace(HeadPosition::try_from(resp)?).await;
  Ok(())
}

pub fn is_head_xy_ok(x: f32, y: f32, align: &Align) -> crate::Result<bool> {
  let (x, y) = offsets_to_head::get_aligned_xy(x, y, align)?;
  Ok((0.0..=600.0).contains(&y) && (0.0..=615.0).contains(&x))
}

// Preferred way to move (updates frontend continuously)
pub async fn move_wait(args: HeadMoveTo) -> crate::Result<()> {
  #[cfg(feature = "simulate")]
  return Ok(());

  let moveman = get_moveman().await;
  let nozzleman = get_nozzleman().await;
  // Request get dropped if not idle
  nozzleman.wait_for_idle().await?;
  nozzleman.zero_nozzles().await?;
  nozzleman.wait_for_idle().await?;

  let waypoint = Waypoint::try_from(args)?;
  moveman.move_xy(waypoint).await?;

  // Manual loop to update positions
  loop {
    // Re-assert to avoid race-conditions
    // FIXME: could be done with mutex?
    // nozzleman.zero_nozzles().await?;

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

// Does NOT update the frontend and only sends the command
pub async fn move_ignore(args: HeadMoveTo) -> crate::Result<()> {
  #[cfg(feature = "simulate")]
  return Ok(());

  let moveman = get_moveman().await;
  let nozzleman = get_nozzleman().await;
  nozzleman.zero_nozzles().await?;
  nozzleman.wait_for_idle().await?;

  let waypoint = Waypoint::try_from(args)?;
  moveman.move_xy(waypoint).await?;

  Ok(())
}
