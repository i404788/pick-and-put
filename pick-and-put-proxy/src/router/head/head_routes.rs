use futures::Stream;
use qubit_macros::handler;

use crate::RouteCtx;

use super::*;

#[handler(mutation)]
pub async fn head_move_to_wait(_ctx: RouteCtx, args: HeadMoveTo) -> crate::Result<()> {
  move_and_wait(args).await
}

#[handler(mutation)]
pub async fn head_move_to_feeder_wait(
  _ctx: RouteCtx,
  feeder_id: u8,
  align: Align,
) -> crate::Result<()> {
  move_and_wait(HeadMoveTo::new_feeder(feeder_id, align)).await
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
