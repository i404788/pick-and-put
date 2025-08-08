use qubit_macros::handler;

use crate::{RouteCtx, make_router};

use super::*;

#[handler(mutation)]
async fn moveTo(_ctx: RouteCtx, tracks: Vec<u8>, args: ConveyorMoveArgs) -> crate::Result<()> {
  super::move_and_wait(&tracks, &args).await?;
  Ok(())
}

#[handler(mutation)]
async fn action(_ctx: RouteCtx, args: ConveyorAction) -> crate::Result<()> {
  super::conveyor_action(&args).await?;
  Ok(())
}

#[handler(mutation)]
async fn setTrackSize(_ctx: RouteCtx, track_size: f32) -> crate::Result<()> {
  super::conveyor_set_track_size(track_size).await?;
  Ok(())
}

make_router!(
  //
  moveTo,
  action,
  setTrackSize
);
