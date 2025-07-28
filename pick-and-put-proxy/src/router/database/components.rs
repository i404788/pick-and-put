use crate::{
  make_routes,
  router::{database::DatabaseEntry, images::ImageRef},
};

#[qubit::ts(optional_fields)]
#[derive(Default, Debug, Clone, serde::Deserialize, serde::Serialize)]
pub struct Component {
  pub id: uuid::Uuid,
  pub name: String,
  pub description: Option<String>,
  pub value: Option<String>,

  pub feeder_param_id: Option<u32>,
  pub kicad_footprint: Option<String>,

  /// Tested nozzle types for this component.
  /// If none are specified, the component is compatible with all nozzle types.
  pub nozzle_type_ids: Option<Vec<String>>,

  /// This is the ID of the feeder that this component is expected to be in.
  /// Only if the component was in the feeder last time it was used.
  pub expected_in_feeder_id: Option<u32>,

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

  fn image_refs<'a>(&'a mut self) -> Vec<&'a mut ImageRef> {
    self.image.iter_mut().collect()
  }
}

make_routes!(Component);
