use crate::{database::DatabaseEntry, make_db_routes};

#[derive(Default, Debug, Clone, serde::Deserialize, serde::Serialize)]
#[serde(rename_all = "camelCase")]
#[qubit::ts(optional_fields)]

pub struct File {
  id: uuid::Uuid,
  path: String,
  mime_type: String,
  data: Vec<u8>,
}

impl DatabaseEntry for File {
  const PARTITION: &'static str = "files";

  fn get_id(&self) -> uuid::Uuid {
    self.id
  }

  fn set_id(&mut self, id: uuid::Uuid) {
    self.id = id;
  }
}

make_db_routes!(File);
