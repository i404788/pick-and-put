use futures::Stream;
use qubit::handler;

use crate::{RouteCtx, make_router};

use super::*;

#[handler(mutation)]
async fn moveToWait(_ctx: RouteCtx, args: HeadMoveTo) -> crate::Result<()> {
  move_wait(args).await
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
  let moveman = get_moveman().await;
  let status = moveman.status().await?;

  Ok(status.try_into()?)
}

make_router!(moveToWait, initialize, subscribePos, getPos);
