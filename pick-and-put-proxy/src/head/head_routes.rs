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
  offsets_to_head::offsets_scan_nozzles().await
}

#[handler(mutation, name = "scanOffsetCameras")]
async fn scan_offset_cameras(_ctx: RouteCtx) -> crate::Result<()> {
  offsets_to_head::offsets_scan_cameras().await
}

#[handler(subscription, name = "subscribePos")]
async fn subscribe_pos(_ctx: RouteCtx) -> impl Stream<Item = HeadPosition> {
  POSITION.stream()
}

#[handler(query, name = "getPos")]
async fn get_pos(_ctx: RouteCtx) -> crate::Result<HeadPosition> {
  let moveman = get_moveman().await;
  let status = moveman.status().await?;

  Ok(status.try_into()?)
}

make_router!(
  scan_offset_nozzles,
  scan_offset_cameras,
  subscribe_pos,
  move_to_wait,
  initialize,
  get_pos
);
