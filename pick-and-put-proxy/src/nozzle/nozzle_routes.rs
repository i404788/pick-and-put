use qubit_macros::handler;

use crate::RouteCtx;

#[handler(mutation)]
pub async fn nozzle_move_to(_ctx: RouteCtx, args: super::NozzleMoveTo) -> crate::Result<()> {
  super::move_to_wait(&args).await?;
  Ok(())
}

#[handler(mutation)]
pub async fn nozzles_initialize(_ctx: RouteCtx) -> crate::Result<()> {
  super::initialize().await
}

#[handler(mutation)]
pub async fn nozzles_reset(_ctx: RouteCtx) -> crate::Result<()> {
  for id in 1..=8u8 {
    super::action(id, &super::NozzleAction::SuckStop).await?;
  }

  super::initialize().await
}

#[handler(mutation)]
pub async fn nozzle_action(
  _ctx: RouteCtx,
  nozzle_id: u8,
  action: super::NozzleAction,
) -> crate::Result<()> {
  super::action(nozzle_id, &action).await?;
  Ok(())
}

#[handler(query)]
pub async fn nozzle_rotate(_ctx: RouteCtx, args: super::NozzleRotate) -> crate::Result<()> {
  super::rotate(&args).await?;

  Ok(())
}
