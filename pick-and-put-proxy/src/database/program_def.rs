use facet::Facet;
use feox_db::DatabaseModel;
use rkyv::{Archive, Deserialize, Serialize};
use ulid::Ulid;

#[derive(Default, Debug, Clone, serde::Deserialize, serde::Serialize, Facet)]
#[serde(rename_all = "camelCase")]
#[qubit::ts(optional_fields)]
pub struct ProgramDef {
  #[ts(as = "String")]
  pub id: Ulid,
  pub name: String,
  pub description: Option<String>,
  pub kicad_file_path: String,

  pub components: Vec<ProgramDefComp>,
  pub fiducials: Vec<ProgramDefFiducial>,

  pub board_size: (f32, f32),

  pub created_at: chrono::DateTime<chrono::Utc>,
  pub last_used: Option<chrono::DateTime<chrono::Utc>>,
}

#[derive(
  Debug, Clone, serde::Deserialize, serde::Serialize, Archive, Serialize, Deserialize, Facet,
)]
#[serde(rename_all = "camelCase")]
#[qubit::ts(optional_fields)]
pub struct ProgramDefFiducial {
  pub name: Option<String>,
  pub x: f32,
  pub y: f32,
  pub inverted: Option<bool>,
  #[serde(default)]
  pub outer_flash: bool,
}

/// Placement Item from input file
#[derive(
  Debug, Clone, serde::Deserialize, serde::Serialize, Archive, Serialize, Deserialize, Facet,
)]
#[serde(rename_all = "camelCase")]
#[qubit::ts(optional_fields)]
pub struct ProgramDefComp {
  /// The id of the component definition
  #[ts(as = "String")]
  pub id: Ulid,
  /// The specific value
  pub value: Option<String>,
  pub angle: Option<f32>,
  pub x: f32,
  pub y: f32,
}

impl DatabaseModel for ProgramDef {
  fn partition() -> &'static str {
    "programs"
  }
}

crate::make_feox_db_routes!(ProgramDef, Ulid);
