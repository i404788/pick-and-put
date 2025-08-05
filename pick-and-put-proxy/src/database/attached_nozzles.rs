use crate::make_db_routes;
use crate::{database::DatabaseEntry, images::ImageRef};

#[derive(Debug, Clone, serde::Deserialize, serde::Serialize)]
#[serde(rename_all = "camelCase")]
#[qubit::ts(optional_fields)]
pub struct AttachedNozzle {
  pub id: uuid::Uuid,
  pub name: String,
  pub image: ImageRef,
}

impl DatabaseEntry for AttachedNozzle {
  const PARTITION: &'static str = "attached_nozzles";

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

make_db_routes!(AttachedNozzle);
