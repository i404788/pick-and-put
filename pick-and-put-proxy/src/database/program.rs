use crate::{database::DatabaseEntry, make_db_routes};

#[derive(Default, Debug, Clone, serde::Deserialize, serde::Serialize)]
#[serde(rename_all = "camelCase")]
#[qubit::ts(optional_fields)]
pub struct Program {
  pub id: uuid::Uuid,
  pub name: String,
  pub description: Option<String>,
  pub kicad_file_id: Option<uuid::Uuid>,

  pub components: Vec<ProgramComponent>,
  pub fiducials: Vec<(f32, f32)>,

  pub board_size: (f32, f32),

  pub created_at: chrono::DateTime<chrono::Utc>,
  pub last_used: Option<chrono::DateTime<chrono::Utc>>,
}

#[derive(Debug, Clone, serde::Deserialize, serde::Serialize)]
#[serde(rename_all = "camelCase")]
#[qubit::ts(optional_fields)]
pub struct ProgramComponent {
  pub id: uuid::Uuid,
  pub rotation: Option<f32>,
  pub x: f32,
  pub y: f32,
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

make_db_routes!(Program);
