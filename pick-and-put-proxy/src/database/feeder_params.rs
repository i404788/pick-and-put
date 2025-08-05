use crate::database::DatabaseEntry;
use crate::make_db_routes;

#[derive(Default, Debug, Clone, serde::Deserialize, serde::Serialize)]
#[serde(rename_all = "camelCase")]
#[qubit::ts(optional_fields)]
pub struct FeederParams {
  pub id: uuid::Uuid,

  /// Tested nozzle types for this component.
  /// If none are specified, the component is compatible with all nozzle types.
  pub allowed_nozzle_ids: Option<Vec<uuid::Uuid>>,

  /// The height of the component.
  pub z_size: Option<f32>,

  pub pickup_rotation: Option<f32>,

  pub offset_x: Option<f32>,
  pub offset_y: Option<f32>,
  pub offset_z: Option<i16>,

  pub width: Option<f32>,
  pub height: Option<f32>,
}

impl DatabaseEntry for FeederParams {
  const PARTITION: &'static str = "feeder_params";

  fn get_id(&self) -> uuid::Uuid {
    self.id
  }

  fn set_id(&mut self, id: uuid::Uuid) {
    self.id = id;
  }
}

make_db_routes!(FeederParams);
