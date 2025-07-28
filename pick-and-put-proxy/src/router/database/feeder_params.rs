use crate::{make_routes, router::database::DatabaseEntry};

#[qubit::ts(optional_fields)]
#[derive(Default, Debug, Clone, serde::Deserialize, serde::Serialize)]
pub struct FeederParams {
  pub id: uuid::Uuid,

  // TODO: What is z-size?
  pub z_size: Option<f64>,

  pub allowed_nozzle_ids: Option<Vec<uuid::Uuid>>,
  pub pickup_rotation: Option<f64>,

  pub offset_x: Option<f64>,
  pub offset_y: Option<f64>,
  pub offset_z: Option<f64>,

  pub width: Option<f64>,
  pub height: Option<f64>,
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

make_routes!(FeederParams);
