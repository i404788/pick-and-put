use facet::Facet;
use feox_db::DatabaseModel;

use nalgebra::Vector3;
use ulid::Ulid;

use crate::math::{Transform, Vec3};

#[derive(Debug, Clone, serde::Deserialize, serde::Serialize, Facet)]
#[serde(rename_all = "camelCase")]
#[qubit::ts(optional_fields)]
pub struct Feeder {
  #[ts(as = "uuid::Uuid")]
  pub id: ulid::Ulid,

  pub name: String,
  pub origin: Transform,

  #[ts(as = "Option<uuid::Uuid>")]
  pub tray_template: Option<ulid::Ulid>,
}

impl Feeder {
  // TODO: add constraint_z & verify that z is the only rotation affected
  pub fn new(name: usize, pos: Vec3, z_rad: f32) -> Self {
    Feeder {
      id: Ulid::new(),
      name: name.to_string(),
      origin: Transform {
        position: pos,
        rotation: nalgebra::UnitQuaternion::from_axis_angle(&Vector3::z_axis(), z_rad).into(),
      },
      tray_template: None,
    }
  }
}

impl DatabaseModel for Feeder {
  fn partition() -> &'static str {
    "feeder"
  }
}

crate::make_feox_db_routes!(Feeder, Ulid);
