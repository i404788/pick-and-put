use facet::Facet;
use feox_db::{DatabaseModel, Table};
use std::collections::BTreeMap;
use ulid::Ulid;

use crate::{camera::CaptureArgs, database::ImageEntry, math::TransformXYZC};

#[derive(Debug, Clone, serde::Deserialize, serde::Serialize, Facet)]
#[serde(rename_all = "camelCase")]
#[qubit::ts(optional_fields)]
pub struct CompDef {
  #[ts(as = "String")]
  pub id: Ulid,
  pub name: String,
  pub description: Option<String>,

  pub tray_params: Option<PickupParams>,
  pub feeder_params: Option<PickupParams>,

  /// How many steps are needed to advance to the next component
  /// in the feeder.
  /// 0 is no steps (shake feeder)
  /// 1 is default
  /// > 1 will step before picking up
  #[serde(default)]
  pub feeder_steps: Option<u8>,

  pub kicad_footprint: Option<String>,

  /// Tested nozzle types for this component.
  /// If none are specified, the component is compatible with all nozzle types.
  #[ts(as = "Option<Vec<String>>")]
  pub allowed_nozzle_ids: Option<Vec<Ulid>>,

  pub size_x: Option<f32>,
  pub size_y: Option<f32>,
  pub size_z: Option<f32>,

  #[ts(as = "Option<String>")]
  pub image: Option<Ulid>,

  /// The different types of this component.
  /// A component can have different values but the same footprint.
  ///
  /// For example, a resister with `10nF`, `100nF`, and `1uF` values.
  /// But exact same build.
  pub values: Vec<String>,

  /// Overrides for nozzle capture
  #[serde(default)]
  pub capture_args: Option<CaptureArgs>,
}

#[derive(Default, Debug, Clone, serde::Deserialize, serde::Serialize, Facet)]
#[serde(rename_all = "camelCase")]
#[qubit::ts(optional_fields)]
pub struct PickupParams {
  pub offset: Option<TransformXYZC>,

  /// Wether the component placement have been confirmed in a program.
  /// If this is false we will ask the first time we place this component.
  pub confirmed: Option<bool>,
}

impl PickupParams {
  /// NOTE: you shouldn't need this, since the feeder contains the rotation
  pub fn into_reverse(self) -> Self {
    Self {
      offset: Some(self.offset.unwrap_or(TransformXYZC::IDENTITY).mirror_xy()),
      confirmed: self.confirmed,
    }

    // Self {
    //   angle: self.angle.map(|o| o + PI),
    //   offset_z: self.offset_z,
    //   offset_x: self.offset_x.map(|o| -o),
    //   offset_y: self.offset_y.map(|o| -o),
    //   confirmed: self.confirmed,
    // }
  }
}

impl DatabaseModel for CompDef {
  fn partition() -> &'static str {
    "components_def"
  }

  fn pre_remove(key: feox_db::Key) {
    let table = Table::<Self>::new();
    let entry = table
      .get_one(key)
      .expect("Entry deleted before pre_remove hook");
    let entry = entry.unarchived().unwrap();

    for image in entry.image.iter() {
      ImageEntry::mark_permanent(*image).unwrap();
    }
  }
}

#[qubit::handler(query, name = "getMany")]
pub fn get_many(_ctx: (), component_ids: Vec<String>) -> crate::Result<BTreeMap<String, CompDef>> {
  let mut out = BTreeMap::new();

  let table = Table::<super::CompDef>::new();
  for idstr in component_ids.into_iter() {
    let id = Ulid::from_string(&idstr)?;
    let entry = table.get_one(id)?;
    let comp = entry.unarchived()?;
    out.insert(idstr, comp);
  }

  Ok(out)
}

#[qubit::handler(query, name = "findByFootprintIds")]
pub fn find_by_footprint_ids(
  _ctx: (),
  footprint_ids: Vec<String>,
) -> crate::Result<BTreeMap<String, CompDef>> {
  let mut out = BTreeMap::new();

  let table = Table::<super::CompDef>::new();
  for comp_entry in table.iter() {
    let comp = comp_entry.unarchived()?;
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
pub fn find_referenced_programs(_ctx: (), id: String) -> crate::Result<Vec<String>> {
  let id = Ulid::from_string(&id)?;
  let table = Table::<super::ProgramDef>::new();
  let programs: Vec<_> = Result::from_iter(table.iter().map(|v| v.unarchived()))?;

  let mut out = Vec::new();
  for program in &programs {
    if program.components.iter().any(|c| c.id == id) {
      out.push(program.id.into());
    }
  }

  Ok(out)
}

crate::make_feox_db_routes!(
  CompDef,
  Ulid,
  // Other routes
  find_by_footprint_ids,
  find_referenced_programs,
  get_many
);
