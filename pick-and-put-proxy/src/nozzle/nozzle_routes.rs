use qubit_macros::handler;

use crate::{RouteCtx, make_router};

#[handler(mutation)]
async fn nozzle_move_to(_ctx: RouteCtx, args: super::NozzleMoveTo) -> crate::Result<()> {
  super::move_to_wait(&args).await?;
  Ok(())
}

#[handler(mutation)]
async fn nozzles_initialize(_ctx: RouteCtx) -> crate::Result<()> {
  super::initialize().await
}

#[handler(mutation)]
async fn nozzles_reset(_ctx: RouteCtx) -> crate::Result<()> {
  super::reset().await
}

#[handler(mutation)]
async fn nozzle_action(
  _ctx: RouteCtx,
  nozzle_id: u8,
  action: super::NozzleAction,
) -> crate::Result<()> {
  super::action(nozzle_id, &action).await?;
  Ok(())
}

#[handler(query)]
async fn nozzle_rotate(_ctx: RouteCtx, args: super::NozzleRotate) -> crate::Result<()> {
  super::rotate(&args).await?;

  Ok(())
}

make_router!(
  nozzle_move_to,
  nozzles_initialize,
  nozzles_reset,
  nozzle_action,
  nozzle_rotate,
);
