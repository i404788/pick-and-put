use facet::Facet;
use feox_db::{DatabaseModel, Key, Table};
use rkyv::{Archive, Deserialize, Serialize};
use ulid::Ulid;

use crate::database::ImageEntry;

#[derive(
  Debug, Clone, serde::Deserialize, serde::Serialize, Archive, Serialize, Deserialize, Facet,
)]
#[serde(rename_all = "camelCase")]
#[qubit::ts(optional_fields)]
pub struct Tray {
  #[ts(as = "String")]
  pub id: ulid::Ulid,
  pub name: String,

  /// Delta between slots in the tray.
  /// From a certain slot start position
  pub slot_delta_x: f32,
  pub slot_delta_y: f32,

  pub slot_count_x: u32,
  pub slot_count_y: u32,

  #[ts(as = "Option<String>")]
  pub slot_empty_image: Option<ulid::Ulid>,
  #[ts(as = "Option<String>")]
  pub slot_filled_image: Option<ulid::Ulid>,

  pub offset_z: Option<f32>,
}

impl DatabaseModel for Tray {
  fn partition() -> &'static str {
    "tray"
  }

  fn pre_insert(&self, _key: Key) {
    for image in self
      .slot_empty_image
      .iter()
      .chain(self.slot_filled_image.iter())
    {
      ImageEntry::mark_permanent(*image).unwrap();
    }
  }

  fn pre_remove(key: Key) {
    let table = Table::<Tray>::new();
    let entry = table
      .get_one(key)
      .expect("Entry deleted before pre_remove hook");
    let entry = entry.unarchived().unwrap();

    for image in entry
      .slot_empty_image
      .iter()
      .chain(entry.slot_filled_image.iter())
    {
      ImageEntry::mark_temp(*image).unwrap();
    }
  }
}

crate::make_feox_db_routes!(Tray, Ulid);
