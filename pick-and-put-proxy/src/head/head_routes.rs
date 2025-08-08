use futures::Stream;
use qubit_macros::handler;

use crate::{RouteCtx, make_router};

use super::*;

#[handler(mutation)]
async fn moveToWait(_ctx: RouteCtx, args: HeadMoveTo) -> crate::Result<()> {
  move_and_wait(&args).await
}

#[handler(mutation)]
async fn initialize(_ctx: RouteCtx) -> crate::Result<()> {
  super::initialize(true).await
}

#[handler(subscription)]
async fn subscribePos(_ctx: RouteCtx) -> impl Stream<Item = HeadPosition> {
  POSITION.subscribe().await
}

#[handler(query)]
async fn getPos(_ctx: RouteCtx) -> crate::Result<HeadPosition> {
  let pos = get_position().await?;
  Ok(pos)
}

make_router!(moveToWait, initialize, subscribePos, getPos);
