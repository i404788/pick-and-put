use crate::{impl_serialization, make_routes};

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

impl_serialization!(FeederParams);

make_routes!(trait FeederParams {
  partition: "feeder_params",
  fn_name: feeder_params,
});
