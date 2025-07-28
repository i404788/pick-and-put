use crate::{impl_serialization, make_routes, router::images::ImageRef};

#[qubit::ts(optional_fields)]
#[derive(Default, Debug, Clone, serde::Deserialize, serde::Serialize)]
pub struct Component {
  pub id: String,
  pub name: String,
  pub description: Option<String>,
  pub value: Option<String>,

  pub feeder_param_id: Option<u32>,
  pub kicad_footprint: Option<String>,

  /// Tested nozzle types for this component.
  /// If none are specified, the component is compatible with all nozzle types.
  pub nozzle_type_ids: Option<Vec<String>>,

  /// This is the ID of the feeder that this component is expected to be in.
  /// Only if the component was in the feeder last time it was used.
  pub expected_in_feeder_id: Option<u32>,

  pub iamge: Option<ImageRef>,
}

impl_serialization!(Component);

make_routes!(trait Component {
  partition: "components",
  fn_name: component,
  before_put_fn: before_put,
  after_rm_fn: after_rm,
});

pub fn before_put(value: &mut Component) -> crate::Result<()> {
  image_persist(&mut value.image)?;
  Ok(())
}

pub fn after_rm(value: &Component) -> crate::Result<()> {
  image_remove(&value.image)?;
  Ok(())
}
