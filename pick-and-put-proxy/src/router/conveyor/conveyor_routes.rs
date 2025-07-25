use qubit_macros::handler;

use crate::RouteCtx;

use super::*;

#[handler(mutation)]
pub async fn conveyor_move(_ctx: RouteCtx, args: Move) -> crate::Result<()> {
  super::conveyor_move(&args).await?;
  Ok(())
}

#[handler(mutation)]
pub async fn conveyor_action(_ctx: RouteCtx, args: ConveyorAction) -> crate::Result<()> {
  super::conveyor_action(&args).await?;
  Ok(())
}

#[handler(mutation)]
pub async fn conveyor_set_track_size(_ctx: RouteCtx, track_size: f32) -> crate::Result<()> {
  super::conveyor_set_track_size(track_size).await?;
  Ok(())
}
