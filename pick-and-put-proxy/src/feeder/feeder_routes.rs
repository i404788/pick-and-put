use std::collections::BTreeMap;

use crate::{RouteCtx, database::components::Component};

use super::*;

#[qubit_macros::handler(mutation)]
pub async fn feeder_action(_ctx: RouteCtx, id: u8, action: FeederAction) -> crate::Result<()> {
  super::feeder_action(id, action).await
}

/// Returns all the components that are expected to be in feeders.
/// The key is the feeder ID, and the value is the component.
#[qubit_macros::handler(query)]
pub async fn feeder_components(_ctx: RouteCtx) -> crate::Result<BTreeMap<u8, Component>> {
  super::get_feeder_components()
}

/// Marks the following feeder to have component with the given ID in it.
#[qubit_macros::handler(query)]
pub async fn feeder_component_set(
  _ctx: RouteCtx,
  id: u8,
  component_id: uuid::Uuid,
) -> crate::Result<()> {
  super::set_feeder_component(id, component_id)
}
