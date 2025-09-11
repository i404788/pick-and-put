use std::collections::BTreeMap;

use crate::database::DatabaseEntry;
use crate::make_db_routes;

#[derive(Default, Debug, Clone, serde::Deserialize, serde::Serialize)]
#[serde(rename_all = "camelCase")]
#[qubit::ts(optional_fields)]
pub struct CompDef {
  pub id: uuid::Uuid,
  pub name: String,
  pub description: Option<String>,

  pub tray_params: Option<PickupParams>,
  pub feeder_params: Option<PickupParams>,

  pub kicad_footprint: Option<String>,

  /// Tested nozzle types for this component.
  /// If none are specified, the component is compatible with all nozzle types.
  pub allowed_nozzle_ids: Option<Vec<uuid::Uuid>>,

  pub size_x: Option<f32>,
  pub size_y: Option<f32>,
  pub size_z: Option<f32>,

  pub image: Option<uuid::Uuid>,

  /// The different types of this component.
  /// A component can have different values but the same footprint.
  ///
  /// For example, a resister with `10nF`, `100nF`, and `1uF` values.
  /// But exact same build.
  pub values: Vec<String>,
}

#[derive(Default, Debug, Clone, Copy, serde::Deserialize, serde::Serialize)]
#[serde(rename_all = "camelCase")]
#[qubit::ts(optional_fields)]
pub struct PickupParams {
  pub angle: Option<f32>,
  pub offset_x: Option<f32>,
  pub offset_y: Option<f32>,
  pub offset_z: Option<i16>,

  /// Wether the component placement have been confirmed in a program.
  /// If this is false we will ask the first time we place this component.
  pub confirmed: Option<bool>,
}

impl PickupParams {
  pub fn into_reverse(self) -> Self {
    Self {
      angle: self.angle.map(|o| o + 180.),
      offset_z: self.offset_z,
      offset_x: self.offset_x.map(|o| -o),
      offset_y: self.offset_y.map(|o| -o),
      confirmed: self.confirmed,
    }
  }
}

impl DatabaseEntry for CompDef {
  const PARTITION: &'static str = "components_def";

  fn get_id(&self) -> uuid::Uuid {
    self.id
  }

  fn set_id(&mut self, id: uuid::Uuid) {
    self.id = id;
  }

  fn image_ids(&self) -> impl Iterator<Item = &uuid::Uuid> {
    self.image.iter()
  }
}

#[qubit::handler(query, name = "findByFootprintIds")]
pub fn find_by_footprint_ids(
  _ctx: (),
  footprint_ids: Vec<String>,
) -> crate::Result<BTreeMap<String, CompDef>> {
  let mut out = BTreeMap::new();
  for id in CompDef::db_list_ids()? {
    let comp = CompDef::db_get(&id)?;

    if let Some(matched_footprint) = footprint_ids
      .iter()
      .find(|id| comp.kicad_footprint == Some(id.to_string()))
    {
      out.insert(matched_footprint.clone(), comp);
    }
  }

  Ok(out)
}
#[qubit::handler(query, name = "findReferencedPrograms")]
pub fn find_referenced_programs(_ctx: (), id: uuid::Uuid) -> crate::Result<Vec<uuid::Uuid>> {
  let mut out = Vec::new();
  for program in super::ProgramDef::db_get_all()? {
    if program.components.iter().any(|c| c.id == id) {
      out.push(program.id);
    }
  }

  Ok(out)
}

make_db_routes!(
  CompDef,
  // Other routes
  find_by_footprint_ids,
  find_referenced_programs
);
