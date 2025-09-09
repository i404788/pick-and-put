use futures::Stream;
use qubit::handler;

use crate::{RouteCtx, make_router};

use super::*;

#[handler(mutation, name = "moveToWait")]
async fn move_to_wait(_ctx: RouteCtx, args: HeadMoveTo) -> crate::Result<()> {
  move_wait(args).await
}

#[handler(mutation)]
async fn initialize(_ctx: RouteCtx) -> crate::Result<()> {
  super::initialize(true).await
}

#[handler(mutation, name = "scanOffsetNozzles")]
async fn scan_offset_nozzles(_ctx: RouteCtx) -> crate::Result<()> {
  offset_nozzles::scan_offset_nozzles().await
}

#[handler(subscription, name = "subscribePos")]
async fn subscribe_pos(_ctx: RouteCtx) -> impl Stream<Item = HeadPosition> {
  POSITION.subscribe().await
}

#[handler(query, name = "getPos")]
async fn get_pos(_ctx: RouteCtx) -> crate::Result<HeadPosition> {
  let moveman = get_moveman().await;
  let status = moveman.status().await?;

  Ok(status.try_into()?)
}

make_router!(
  move_to_wait,
  scan_offset_nozzles,
  subscribe_pos,
  initialize,
  get_pos
);
