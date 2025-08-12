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

  pub tray_params_id: Option<uuid::Uuid>,
  pub feeder_params_id: Option<uuid::Uuid>,

  pub kicad_footprint: Option<String>,

  /// Tested nozzle types for this component.
  /// If none are specified, the component is compatible with all nozzle types.
  pub allowed_nozzle_ids: Option<Vec<uuid::Uuid>>,

  /// This is the ID of the feeder that this component is expected to be in.
  /// Only if the component was in the feeder last time it was used.
  pub expected_in_feeder_id: Option<u8>,

  pub size_x: Option<f32>,
  pub size_y: Option<f32>,
  pub size_z: Option<f32>,

  pub image: Option<uuid::Uuid>,

  /// The different types of this component.
  /// A component can have different values but the same footprint.
  ///
  /// For example, a resister with `10nF`, `100nF`, and `1uF` values.
  /// But exact same build.
  pub values: Vec<CompDefValue>,
}

#[derive(Default, Debug, Clone, PartialEq, Eq, serde::Deserialize, serde::Serialize)]
#[serde(rename_all = "camelCase")]
#[qubit::ts(optional_fields)]
pub struct CompDefValue {
  /// The value of the component, e.g. `10nF`, `100nF`, `1uF`.
  pub value: Option<String>,
  /// A reference to the component, e.g. `C1`, `R2`.
  pub reference: Option<String>,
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

#[qubit_macros::handler(query)]
pub fn findByFootprintIds(
  _ctx: crate::RouteCtx,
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

make_db_routes!(
  CompDef,
  // Other routes
  findByFootprintIds
);
