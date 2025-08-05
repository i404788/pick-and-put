use qubit_macros::handler;

use crate::{RouteCtx, make_router};

use super::*;

#[handler(mutation)]
async fn r#move(_ctx: RouteCtx, args: Move) -> crate::Result<()> {
  super::conveyor_move(&args).await?;
  Ok(())
}

#[handler(mutation)]
async fn r#do(_ctx: RouteCtx, args: ConveyorAction) -> crate::Result<()> {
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
  r#move,
  r#do,
  setTrackSize
);
