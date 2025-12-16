mod conveyor_routes;
mod conveyor_task;
pub use conveyor_task::*;

use std::sync::LazyLock;

pub use conveyor_routes::router;
use protocol::neoden_k1830::conveyor::{
  BlockState::{Block, Unblock},
  ConveyorMan, ConveyorStatusResponse,
  NeodenConveyorCommand::{self, HomeZero, SetBlock, SetClamp},
};

use tokio::sync::OnceCell;

use crate::{WatchValue, ensure};

pub(crate) static CONVEYOR_STATUS: LazyLock<WatchValue<ConveyorStatus>> =
  LazyLock::new(|| WatchValue::new(ConveyorStatus::default()));

#[qubit::ts]
#[derive(Debug, Clone, Copy, serde::Deserialize, serde::Serialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct ConveyorStatus {
  pub track_1_active: bool,
  pub track_2_active: bool,
  pub track_3_active: bool,

  pub width_initialized: bool,
  pub width_active: bool,
  /// Wether the track has zeroed.
  pub width_zero: bool,

  /// The canner just after the entrance.
  pub scanner_entrance: bool,
  /// The scanner just before the raising block.
  pub scanner_raise: bool,
  /// The scanner just before the pcb blocker.
  pub scanner_blocker: bool,
  /// The scanner just before the exit.
  pub scanner_exit: bool,
  /// Wether the external exit IO is set to ready.
  pub exit_ready: bool,
}

impl From<ConveyorStatusResponse> for ConveyorStatus {
  fn from(value: ConveyorStatusResponse) -> Self {
    ConveyorStatus {
      track_1_active: value.track_1_moving,
      track_2_active: value.track_2_moving,
      track_3_active: value.track_3_moving,
      width_initialized: value.width_initialized,
      width_active: value.width_moving != 0,
      width_zero: value.width_zero != 0,
      scanner_entrance: value.sensor_entrance,
      scanner_raise: value.sensor_raise,
      scanner_blocker: value.sensor_blocker,
      scanner_exit: value.sensor_exit,
      exit_ready: value.exit_ready,
    }
  }
}

static CONVEYORMAN: tokio::sync::OnceCell<ConveyorMan> = OnceCell::const_new();

pub async fn get_conveyorman() -> &'static ConveyorMan {
  CONVEYORMAN
    .get_or_init(async || ConveyorMan::new().await)
    .await
}

pub async fn conveyor_set_track_size(
  track_size: f32,
  force: bool,
) -> crate::Result<ConveyorStatus> {
  ensure!(
    ARG,
    (50.0..=200.0).contains(&track_size),
    "Size must be between 50 and 200, got: {track_size}",
  );

  let convman = get_conveyorman().await;
  let status = convman.set_track_width(track_size, force).await?;

  ensure!(
    status.width_initialized,
    "Conveyor has not initialized yet. Please zero the track",
  );

  Ok(status.into())
}

#[qubit::ts]
#[derive(Debug, Clone, Copy, serde::Deserialize, serde::Serialize)]
pub enum ConveyorAction {
  Raise,
  Lower,
  Block,
  Unblock,
  TrackZero,
}

pub async fn conveyor_action(action: &ConveyorAction) -> crate::Result<ConveyorStatus> {
  let convman = get_conveyorman().await;

  match action {
    ConveyorAction::Raise => convman.command(SetClamp { pressure: 1. }),
    ConveyorAction::Lower => convman.command(SetClamp { pressure: 0. }),
    ConveyorAction::Block => convman.command(SetBlock { state: Block }),
    ConveyorAction::Unblock => convman.command(SetBlock { state: Unblock }),
    ConveyorAction::TrackZero => convman.command(HomeZero { one: false }),
  }
  .await?;

  convman.wait_until_idle().await?;
  Ok(convman.status().await?.into())
}

#[qubit::ts(optional_fields)]
#[derive(Default, Debug, Clone, Copy, serde::Deserialize, serde::Serialize)]
pub struct ConveyorMoveArgs {
  pub mm: f32,
  pub speed: Option<f32>,
  pub torque: Option<i16>,
  pub acceleration: Option<f32>,
}

impl ConveyorMoveArgs {
  pub fn new(mm: f32) -> Self {
    Self {
      mm,
      speed: Some(500.0),
      acceleration: Some(1500.0),
      torque: None,
    }
  }

  pub fn with_acceleration(mut self, acceleration: f32) -> Self {
    self.acceleration = Some(acceleration);
    self
  }

  pub fn get_command(&self, track_id: u8) -> NeodenConveyorCommand {
    protocol::neoden_k1830::conveyor::NeodenConveyorCommand::Move {
      track_id,
      steps: self.mm / 0.725,
      speed: self.speed.unwrap_or(500.),
      accel: self.acceleration.unwrap_or(1500.),
      torque: self.torque.unwrap_or(100),
    }
  }
}

pub async fn conveyor_status() -> crate::Result<ConveyorStatus> {
  let conveyorman = get_conveyorman().await;
  let status: ConveyorStatus = conveyorman.status().await?.into();
  tokio::spawn(CONVEYOR_STATUS.replace(status.clone()));

  Ok(status)
}
