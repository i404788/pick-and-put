use std::collections::BTreeMap;

use crate::{
  RouteCtx,
  database::{CompDef, DatabaseEntryDb},
  make_router,
};

use super::*;

#[qubit_macros::handler(mutation)]
async fn action(_ctx: RouteCtx, id: u8, do_action: FeederAction) -> crate::Result<()> {
  super::feeder_action(id, do_action).await
}

/// Returns all the components that are expected to be in feeders.
/// The key is the feeder ID, and the value is the component.
#[qubit_macros::handler(query)]
async fn getAttached(_ctx: RouteCtx) -> crate::Result<BTreeMap<u8, CompDef>> {
  super::FeedersAttached::get()
    .feeders
    .iter()
    .map(|(&id, &comp_def_id)| {
      let comp_def = CompDef::db_get(&comp_def_id)?;
      Ok((id, comp_def))
    })
    .collect()
}

/// Marks the following feeder to have component with the given ID in it.
#[qubit_macros::handler(mutation)]
async fn setAttached(_ctx: RouteCtx, id: u8, comp_def_id: uuid::Uuid) -> crate::Result<()> {
  let mut feeders = super::FeedersAttached::get();
  feeders.insert(id, comp_def_id);
  feeders.save();

  Ok(())
}

/// Marks the following feeder to have component with the given ID in it.
#[qubit_macros::handler(mutation)]
async fn clearAttached(_ctx: RouteCtx, id: u8) -> crate::Result<()> {
  let mut feeders = super::FeedersAttached::get();
  feeders.clear(id);
  feeders.save();

  Ok(())
}

make_router!(
  //
  action,
  getAttached,
  setAttached,
  clearAttached
);
