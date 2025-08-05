use qubit_macros::handler;

use crate::{RouteCtx, make_router};

#[handler(mutation)]
async fn moveTo(_ctx: RouteCtx, args: super::NozzleMoveTo) -> crate::Result<()> {
  super::move_to_wait(&args).await?;
  Ok(())
}

#[handler(mutation)]
async fn initialize(_ctx: RouteCtx) -> crate::Result<()> {
  super::initialize().await
}

#[handler(mutation)]
async fn reset(_ctx: RouteCtx) -> crate::Result<()> {
  super::reset().await
}

#[handler(mutation)]
async fn action(
  _ctx: RouteCtx,
  nozzle_id: u8,
  do_action: super::NozzleAction,
) -> crate::Result<()> {
  super::action(nozzle_id, &do_action).await?;
  Ok(())
}

#[handler(query)]
async fn rotate(_ctx: RouteCtx, args: super::NozzleRotate) -> crate::Result<()> {
  super::rotate(&args).await?;

  Ok(())
}

make_router!(
  //
  moveTo, initialize, reset, action, rotate,
);
