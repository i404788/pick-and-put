use crate::{database::DatabaseEntry, make_db_routes};

#[derive(Default, Debug, Clone, serde::Deserialize, serde::Serialize)]
#[serde(rename_all = "camelCase")]
#[qubit::ts(optional_fields)]
pub struct ProgramDef {
  pub id: uuid::Uuid,
  pub name: String,
  pub description: Option<String>,
  pub kicad_file_path: String,

  pub components: Vec<ProgramDefComp>,
  pub fiducials: Vec<ProgramDefFiducial>,

  pub board_size: (f32, f32),

  pub created_at: chrono::DateTime<chrono::Utc>,
  pub last_used: Option<chrono::DateTime<chrono::Utc>>,
}

#[derive(Debug, Clone, serde::Deserialize, serde::Serialize)]
#[serde(rename_all = "camelCase")]
#[qubit::ts(optional_fields)]
pub struct ProgramDefFiducial {
  pub name: Option<String>,
  pub x: f32,
  pub y: f32,
  pub inverted: Option<bool>,
}

#[derive(Debug, Clone, serde::Deserialize, serde::Serialize, PartialEq, PartialOrd)]
#[serde(rename_all = "camelCase")]
#[qubit::ts(optional_fields)]
pub struct ProgramDefComp {
  pub id: uuid::Uuid,
  pub value: Option<String>,
  pub angle: Option<f32>,
  pub x: f32,
  pub y: f32,
}

impl DatabaseEntry for ProgramDef {
  const PARTITION: &'static str = "programs";

  fn get_id(&self) -> uuid::Uuid {
    self.id
  }

  fn set_id(&mut self, id: uuid::Uuid) {
    self.id = id;
  }
}

make_db_routes!(ProgramDef);
