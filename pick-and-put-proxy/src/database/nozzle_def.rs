use std::iter;

use facet::Facet;
use feox_db::DatabaseModel;
use rkyv::{Archive, Deserialize, Serialize};
use ulid::Ulid;

#[derive(
  Debug, Clone, serde::Deserialize, serde::Serialize, Archive, Serialize, Deserialize, Facet,
)]
#[serde(rename_all = "camelCase")]
#[qubit::ts(optional_fields)]
pub struct NozzleDef {
  #[ts(as = "uuid::Uuid")]
  pub id: ulid::Ulid,
  pub name: String,
  #[ts(as = "uuid::Uuid")]
  pub image: ulid::Ulid,
}

impl DatabaseModel for NozzleDef {
  fn partition() -> &'static str {
    "nozzle_defs"
  }
}

crate::make_feox_db_routes!(NozzleDef, Ulid);
