use std::collections::BTreeMap;

use facet::Facet;
use feox_db::{DatabaseModel, Table};

use ulid::Ulid;

use crate::{
  RouteCtx,
  math::{TransformXYZC, Vec3},
};

#[derive(Debug, Clone, serde::Deserialize, serde::Serialize, Facet)]
#[qubit::ts]
#[repr(C)]
pub enum Behaviour {
  Tray(#[ts(as = "String")] ulid::Ulid),
  Feeder,
}

#[derive(Debug, Clone, serde::Deserialize, serde::Serialize, Facet)]
#[serde(rename_all = "camelCase")]
#[qubit::ts(optional_fields)]
pub struct Feeder {
  #[ts(as = "String")]
  pub id: ulid::Ulid,
  pub name: String,
  pub namespace: String,

  pub origin: TransformXYZC,

  pub behaviour: Behaviour,
}

impl Feeder {
  pub fn new(name: u64, namespace: String, pos: Vec3, z_rad: f32) -> Self {
    Feeder {
      id: ulid::Ulid::new(),
      name: name.to_string(),
      namespace,
      origin: TransformXYZC {
        position: pos,
        c: z_rad,
      },
      behaviour: Behaviour::Feeder,
    }
  }
}

impl DatabaseModel for Feeder {
  fn partition() -> &'static str {
    "feeder"
  }
}

/// Get all feeders by namespace.name
#[qubit::handler(query, name = "getFeeders")]
async fn get_feeders(_ctx: RouteCtx) -> crate::Result<BTreeMap<String, BTreeMap<String, Feeder>>> {
  let table = Table::<Feeder>::new();

  let mut namespaces = BTreeMap::<String, BTreeMap<String, Feeder>>::new();

  for entry in table.iter() {
    let feeder = entry.unarchived()?;
    let namespace = namespaces.entry(feeder.namespace.clone()).or_default();
    namespace.entry(feeder.name.clone()).or_insert(feeder);
  }

  Ok(namespaces)
}

crate::make_feox_db_routes!(Feeder, Ulid);
