use futures::Stream;
use qubit_macros::handler;

use crate::{RouteCtx, make_router};

use super::*;

#[handler(mutation)]
async fn head_move_to_wait(_ctx: RouteCtx, args: HeadMoveTo) -> crate::Result<()> {
  move_and_wait(args).await
}

#[handler(mutation)]
async fn head_initialize(_ctx: RouteCtx) -> crate::Result<()> {
  initialize(true).await
}

#[handler(subscription)]
async fn head_subscribe_position(_ctx: RouteCtx) -> impl Stream<Item = HeadPosition> {
  POSITION.subscribe().await
}

#[handler(query)]
async fn head_get_position(_ctx: RouteCtx) -> crate::Result<HeadPosition> {
  let pos = get_position().await?;
  Ok(pos)
}

make_router!(
  head_move_to_wait,
  head_initialize,
  head_subscribe_position,
  head_get_position
);
