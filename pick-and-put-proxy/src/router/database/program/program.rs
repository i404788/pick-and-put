use crate::{make_routes, router::database::DatabaseEntry};

use super::ProgramStep;

#[derive(Default, Debug, Clone, serde::Deserialize, serde::Serialize)]
#[serde(rename_all = "camelCase")]
#[qubit::ts(optional_fields)]
struct Program {
  id: uuid::Uuid,
  name: String,
  description: Option<String>,
  kicad_file_id: Option<uuid::Uuid>,

  created_at: chrono::DateTime<chrono::Utc>,
  last_used: Option<chrono::DateTime<chrono::Utc>>,

  steps: Vec<ProgramStep>,
}

impl DatabaseEntry for Program {
  const PARTITION: &'static str = "programs";

  fn get_id(&self) -> uuid::Uuid {
    self.id
  }

  fn set_id(&mut self, id: uuid::Uuid) {
    self.id = id;
  }
}

make_routes!(Program);
