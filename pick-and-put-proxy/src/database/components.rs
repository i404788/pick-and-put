use std::collections::BTreeMap;

use crate::database::DatabaseEntry;
use crate::images::ImageRef;
use crate::make_db_routes;

#[derive(Default, Debug, Clone, serde::Deserialize, serde::Serialize)]
#[serde(rename_all = "camelCase")]
#[qubit::ts(optional_fields)]
pub struct Component {
  pub id: uuid::Uuid,
  pub name: String,
  pub description: Option<String>,
  pub value: Option<String>,

  pub feeder_param_id: Option<uuid::Uuid>,
  pub kicad_footprint: Option<String>,

  /// This is the ID of the feeder that this component is expected to be in.
  /// Only if the component was in the feeder last time it was used.
  pub expected_in_feeder_id: Option<u8>,

  pub image: Option<ImageRef>,
}

impl DatabaseEntry for Component {
  const PARTITION: &'static str = "components";

  fn get_id(&self) -> uuid::Uuid {
    self.id
  }

  fn set_id(&mut self, id: uuid::Uuid) {
    self.id = id;
  }

  fn image_refs(&mut self) -> Vec<&mut ImageRef> {
    self.image.iter_mut().collect()
  }
}

#[qubit_macros::handler(query)]
pub fn findByFootprintIds(
  _ctx: crate::RouteCtx,
  footprint_ids: Vec<String>,
) -> crate::Result<BTreeMap<String, Component>> {
  let mut out = BTreeMap::new();
  for id in Component::db_list_ids()? {
    let comp = Component::db_get(&id)?;

    if let Some(matched_footprint) = footprint_ids
      .iter()
      .find(|id| comp.kicad_footprint == Some(id.to_string()))
    {
      out.insert(matched_footprint.clone(), comp);
    }
  }

  Ok(out)
}

make_db_routes!(
  Component,
  // Other routes
  findByFootprintIds
);
