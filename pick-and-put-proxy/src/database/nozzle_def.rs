use std::iter;

use crate::database::DatabaseEntry;

#[derive(Debug, Clone, serde::Deserialize, serde::Serialize)]
#[serde(rename_all = "camelCase")]
#[qubit::ts(optional_fields)]
pub struct NozzleDef {
  pub id: uuid::Uuid,
  pub name: String,
  pub image: uuid::Uuid,
}

impl DatabaseEntry for NozzleDef {
  const PARTITION: &'static str = "nozzle_defs";

  fn get_id(&self) -> uuid::Uuid {
    self.id
  }

  fn set_id(&mut self, id: uuid::Uuid) {
    self.id = id;
  }

  fn image_ids(&self) -> impl Iterator<Item = &uuid::Uuid> {
    iter::once(&self.image)
  }
}

crate::make_db_routes!(NozzleDef);
