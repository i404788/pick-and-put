use crate::{database::DatabaseEntry, images::ImageRef};

#[derive(Debug, Clone, serde::Deserialize, serde::Serialize)]
#[serde(rename_all = "camelCase")]
#[qubit::ts(optional_fields)]
pub struct NozzleDef {
  pub id: uuid::Uuid,
  pub name: String,
  pub image: ImageRef,
}

impl DatabaseEntry for NozzleDef {
  const PARTITION: &'static str = "nozzle_defs";

  fn get_id(&self) -> uuid::Uuid {
    self.id
  }

  fn set_id(&mut self, id: uuid::Uuid) {
    self.id = id;
  }

  fn image_refs(&mut self) -> Vec<&mut ImageRef> {
    vec![&mut self.image]
  }
}

crate::make_db_routes!(NozzleDef);
