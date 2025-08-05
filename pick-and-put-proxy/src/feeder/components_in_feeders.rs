use std::collections::BTreeMap;

use crate::database::DatabaseEntryDb;
use crate::database::components::Component;

pub fn get_feeder_components() -> crate::Result<BTreeMap<u8, Component>> {
  let mut out = BTreeMap::new();
  for id in Component::db_list_ids()? {
    let component = Component::db_get(&id)?;

    if let Some(feeder_id) = component.expected_in_feeder_id {
      out.insert(feeder_id, component);
    }
  }

  Ok(out)
}

pub fn set_feeder_component(feeder_id: u8, component_id: uuid::Uuid) -> crate::Result<()> {
  for comp in get_feeder_components()?.values_mut() {
    if comp.expected_in_feeder_id == Some(feeder_id) {
      comp.expected_in_feeder_id = None;
      comp.db_put()?;
    }
  }

  let mut component = Component::db_get(&component_id)?;
  component.expected_in_feeder_id = Some(feeder_id);
  component.db_put()?;

  Ok(())
}
