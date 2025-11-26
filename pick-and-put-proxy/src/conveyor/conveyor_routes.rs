use qubit::handler;

use crate::{RouteCtx, make_router};

use super::*;

#[handler(mutation, name = "moveTo")]
async fn move_to(_ctx: RouteCtx, tracks: Vec<u8>, args: ConveyorMoveArgs) -> crate::Result<()> {
  let conveyorman = get_conveyorman().await;

  for track_id in tracks.into_iter() {
    conveyorman
      .command(
        protocol::neoden_k1830::conveyor::NeodenConveyorCommand::Move {
          track_id,
          torque: args.torque.unwrap_or(100),
          steps: args.mm / 0.725,
          speed: args.speed.unwrap_or(500.),
          accel: args.acceleration.unwrap_or(1500.),
        },
      )
      .await?;
  }

  conveyorman.wait_until_idle().await?;

  Ok(())
}

#[handler(mutation)]
async fn action(_ctx: RouteCtx, args: ConveyorAction) -> crate::Result<()> {
  super::conveyor_action(&args).await?;
  Ok(())
}

#[handler(mutation, name = "setTrackSize")]
async fn set_track_size(_ctx: RouteCtx, track_size: f32) -> crate::Result<()> {
  super::conveyor_set_track_size(track_size, false).await?;
  Ok(())
}

#[handler(query)]
async fn status(_ctx: RouteCtx) -> crate::Result<ConveyorStatus> {
  super::conveyor_status().await
}

make_router!(
  //
  action,
  status,
  move_to,
  set_track_size
);
