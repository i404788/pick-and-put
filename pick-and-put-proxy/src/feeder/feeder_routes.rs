use std::collections::BTreeMap;

use crate::{RouteCtx, make_router};

use super::*;

#[qubit::handler(mutation)]
async fn action(_ctx: RouteCtx, id: u8, do_action: FeederAction) -> crate::Result<()> {
  let mut feederman = get_feederman().await.lock().await;

  match do_action {
    FeederAction::Open => feederman.open_one(id as usize).await?,
    FeederAction::Close => feederman.close_one(id as usize).await?,
  };

  Ok(())
}

/// Returns all the components that are expected to be in feeders.
/// The key is the feeder ID, and the value is the component.
#[qubit::handler(query)]
async fn getAttached(_ctx: RouteCtx) -> crate::Result<BTreeMap<u8, (uuid::Uuid, Option<String>)>> {
  Ok(super::FeedersAttached::get().feeders.clone())
}

/// Marks the following feeder to have component with the given ID in it.
#[qubit::handler(mutation)]
async fn setAttached(
  _ctx: RouteCtx,
  id: u8,
  comp_def_id: uuid::Uuid,
  value: Option<String>,
) -> crate::Result<()> {
  let mut feeders = super::FeedersAttached::get();
  feeders.insert(id, comp_def_id, value);
  feeders.save();

  Ok(())
}

/// Marks the following feeder to have component with the given ID in it.
#[qubit::handler(mutation)]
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
