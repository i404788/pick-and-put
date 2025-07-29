use futures::Stream;
use qubit_macros::handler;

use crate::RouteCtx;

use super::*;

#[handler(mutation)]
pub async fn head_move_to_wait(_ctx: RouteCtx, args: HeadMoveTo) -> crate::Result<()> {
  move_and_wait(args).await
}

#[handler(mutation)]
pub async fn find_feeder_xy(_ctx: RouteCtx, feeder_id: u8) -> crate::Result<(f32, f32)> {
  offsets::feeder_location(feeder_id)
}

#[handler(subscription)]
pub async fn head_subscribe_position(_ctx: RouteCtx) -> impl Stream<Item = HeadPosition> {
  POSITION.subscribe().await
}

#[handler(query)]
pub async fn head_get_position(_ctx: RouteCtx) -> crate::Result<HeadPosition> {
  let pos = get_position().await?;
  Ok(pos)
}
