use std::collections::BTreeMap;

use protocol::neoden_k1830::move_nozzle::AirMode::Stop;
use qubit::handler;

use crate::{
  RouteCtx,
  database::{DatabaseEntryDb, NozzleDef},
  make_router,
  nozzle::get_nozzleman,
};

#[handler(mutation)]
async fn moveTo(_ctx: RouteCtx, args: super::NozzleMoveTo) -> crate::Result<()> {
  let nozzleman = get_nozzleman().await;

  nozzleman
    .move_nozzle(args.id, args.position as f32 / 100., args.speed, args.accel)
    .await?;
  nozzleman.wait_for_idle().await?;

  Ok(())
}

#[handler(mutation)]
async fn initialize(_ctx: RouteCtx) -> crate::Result<()> {
  let nozzleman = get_nozzleman().await;
  for i in 0..8 {
    nozzleman.set_air_control(i, Stop).await?;
  }
  nozzleman.zero_nozzles().await?;
  Ok(())
}

#[handler(mutation)]
async fn reset(_ctx: RouteCtx) -> crate::Result<()> {
  let nozzleman = get_nozzleman().await;
  // TODO: check if zero also rotates to 0
  nozzleman.zero_nozzles().await?;

  Ok(())
}

#[handler(mutation)]
async fn action(
  _ctx: RouteCtx,
  nozzle_id: u8,
  do_action: super::NozzleAction,
) -> crate::Result<()> {
  let nozzleman = get_nozzleman().await;
  nozzleman
    .set_air_control(nozzle_id, do_action.into())
    .await?;

  Ok(())
}

#[handler(query)]
async fn rotate(_ctx: RouteCtx, args: super::NozzleRotate) -> crate::Result<()> {
  let nozzleman = get_nozzleman().await;
  nozzleman
    .rotate_nozzle(args.id, args.degrees, args.speed, args.acceleration)
    .await?;

  Ok(())
}

/// Returns all the components that are expected to be in feeders.
/// The key is the feeder ID, and the value is the component.
#[qubit::handler(query)]
async fn getAttached(_ctx: RouteCtx) -> crate::Result<BTreeMap<u8, NozzleDef>> {
  super::NozzlesAttached::get()
    .nozzles
    .iter()
    .map(|(&id, &comp_def_id)| {
      let comp_def = NozzleDef::db_get(&comp_def_id)?;
      Ok((id, comp_def))
    })
    .collect()
}

/// Marks the following feeder to have component with the given ID in it.
#[qubit::handler(mutation)]
async fn setAttached(_ctx: RouteCtx, id: u8, nozzle_def_id: uuid::Uuid) -> crate::Result<()> {
  let mut nozzles = super::NozzlesAttached::get();
  nozzles.insert(id, nozzle_def_id);
  nozzles.save();

  Ok(())
}

/// Marks the following feeder to have component with the given ID in it.
#[qubit::handler(mutation)]
async fn clearAttached(_ctx: RouteCtx, id: u8) -> crate::Result<()> {
  let mut nozzles = super::NozzlesAttached::get();
  nozzles.clear(id);
  nozzles.save();

  Ok(())
}

make_router!(
  initialize,
  reset,
  action,
  rotate,
  moveTo,
  getAttached,
  setAttached,
  clearAttached,
);
