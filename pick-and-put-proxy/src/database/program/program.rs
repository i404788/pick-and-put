use crate::{database::DatabaseEntry, make_routes};

use super::ProgramStep;

#[derive(Default, Debug, Clone, serde::Deserialize, serde::Serialize)]
#[serde(rename_all = "camelCase")]
#[qubit::ts(optional_fields)]
struct Program {
  id: uuid::Uuid,
  name: String,
  description: Option<String>,
  kicad_file_id: Option<uuid::Uuid>,

  components: Vec<ProgramComponent>,
  fiducials: Vec<(f32, f32)>,

  created_at: chrono::DateTime<chrono::Utc>,
  last_used: Option<chrono::DateTime<chrono::Utc>>,
}

#[derive(Debug, Clone, serde::Deserialize, serde::Serialize)]
#[serde(rename_all = "camelCase")]
#[qubit::ts(optional_fields)]
struct ProgramComponent {
  component_id: uuid::Uuid,
  rotation: f64,
  x: f64,
  y: f64,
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
