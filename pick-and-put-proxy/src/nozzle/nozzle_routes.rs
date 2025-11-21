use crate::database::singletons::{NozzlesAttached, SingletonModel};
use crate::{RouteCtx, database::NozzleDef, make_router, nozzle::get_nozzleman};
use feox_db::Table;
use qubit::handler;
use std::collections::BTreeMap;

#[handler(mutation, name = "moveTo")]
async fn move_to(_ctx: RouteCtx, args: super::NozzleMoveTo) -> crate::Result<()> {
  #[cfg(feature = "simulate")]
  return Ok(());

  let nozzleman = get_nozzleman().await;

  nozzleman
    .move_nozzle(args.id, args.position, args.speed, args.accel)
    .await?;
  nozzleman.wait_for_idle().await?;

  Ok(())
}

#[handler(mutation)]
async fn reset(_ctx: RouteCtx) -> crate::Result<()> {
  #[cfg(feature = "simulate")]
  return Ok(());

  let nozzleman = get_nozzleman().await;
  nozzleman.reset().await?;

  Ok(())
}

#[handler(mutation)]
async fn action(
  _ctx: RouteCtx,
  nozzle_id: u8,
  do_action: super::NozzleAction,
) -> crate::Result<()> {
  #[cfg(feature = "simulate")]
  return Ok(());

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
#[qubit::handler(query, name = "getAttached")]
async fn get_attached(_ctx: RouteCtx) -> crate::Result<BTreeMap<u8, NozzleDef>> {
  let table = Table::<NozzleDef>::new();
  NozzlesAttached::load()
    .nozzles
    .iter()
    .map(|(&id, &comp_def_id)| {
      let comp_def = table.get_one(comp_def_id)?;
      Ok((id, comp_def.unarchived()?))
    })
    .collect()
}

/// Marks the following feeder to have component with the given ID in it.
#[qubit::handler(mutation, name = "setAttached")]
async fn set_attached(_ctx: RouteCtx, id: u8, nozzle_def_id: String) -> crate::Result<()> {
  let mut nozzles = NozzlesAttached::load();
  nozzles.insert(id, ulid::Ulid::from_string(&nozzle_def_id).unwrap());
  nozzles.save();

  Ok(())
}

/// Marks the following feeder to have component with the given ID in it.
#[qubit::handler(mutation, name = "clearAttached")]
async fn clear_attached(_ctx: RouteCtx, id: u8) -> crate::Result<()> {
  let mut nozzles = NozzlesAttached::load();
  nozzles.clear(id);
  nozzles.save();

  Ok(())
}

make_router!(
  reset,
  action,
  rotate,
  move_to,
  get_attached,
  set_attached,
  clear_attached,
);
