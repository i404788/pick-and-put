use std::collections::BTreeMap;

use crate::{RouteCtx, database::components::Component, make_router};

use super::*;

#[qubit_macros::handler(mutation)]
async fn action(_ctx: RouteCtx, id: u8, do_action: FeederAction) -> crate::Result<()> {
  super::feeder_action(id, do_action).await
}

/// Returns all the components that are expected to be in feeders.
/// The key is the feeder ID, and the value is the component.
#[qubit_macros::handler(query)]
async fn componentsActive(_ctx: RouteCtx) -> crate::Result<BTreeMap<u8, Component>> {
  super::get_feeder_components()
}

/// Marks the following feeder to have component with the given ID in it.
#[qubit_macros::handler(mutation)]
async fn componentSetActive(_ctx: RouteCtx, id: u8, component_id: uuid::Uuid) -> crate::Result<()> {
  super::set_feeder_component(id, component_id)
}

make_router!(
  //
  action,
  componentsActive,
  componentSetActive
);
