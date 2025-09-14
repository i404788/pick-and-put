use facet::Facet;
use feox_db::{DatabaseModel, Key};
use rkyv::{Archive, Deserialize, Serialize};
use ulid::Ulid;

use crate::database::ImageEntry;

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

  fn pre_remove(key: Key) {
    let table = feox_db::Table::<NozzleDef>::new();
    let entry = table
      .get_one(key)
      .expect("Entry deleted before pre_remove hook");
    let entry = entry.unarchived().unwrap();

    let image_id = uuid::Uuid::from_u128(entry.image.0.into());
    ImageEntry::mark_permanent(&image_id).unwrap();
  }
}

crate::make_feox_db_routes!(NozzleDef, Ulid);
