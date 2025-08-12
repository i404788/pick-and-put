use crate::database::DatabaseEntry;
use crate::make_db_routes;

#[derive(Default, Debug, Clone, serde::Deserialize, serde::Serialize)]
#[serde(rename_all = "camelCase")]
#[qubit::ts(optional_fields)]
pub struct PickupParams {
  pub id: uuid::Uuid,

  pub pickup_angle: Option<f32>,
  pub pickup_offset_x: Option<f32>,
  pub pickup_offset_y: Option<f32>,
  pub pickup_offset_z: Option<i16>,

  /// Wether the component placement have been confirmed in a program.
  /// If this is false we will ask the first time we place this component.
  pub confirmed: Option<bool>,
}

impl DatabaseEntry for PickupParams {
  const PARTITION: &'static str = "pickup_params";

  fn get_id(&self) -> uuid::Uuid {
    self.id
  }

  fn set_id(&mut self, id: uuid::Uuid) {
    self.id = id;
  }
}

make_db_routes!(PickupParams);
