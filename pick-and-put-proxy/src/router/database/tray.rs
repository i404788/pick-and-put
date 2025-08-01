use crate::{
  make_routes,
  router::{database::DatabaseEntry, images::ImageRef},
};

#[derive(Default, Debug, Clone, serde::Deserialize, serde::Serialize)]
#[serde(rename_all = "camelCase")]
#[qubit::ts(optional_fields)]
pub struct Tray {
  pub id: uuid::Uuid,
  pub name: String,

  /// Delta between slots in the tray.
  /// From a certain slot start position
  pub slot_delta_x: f32,
  pub slot_delta_y: f32,

  pub slot_count_x: u32,
  pub slot_count_y: u32,

  pub slot_empty_image: Option<ImageRef>,
  pub slot_filled_image: Option<ImageRef>,

  pub last_used_x: f32,
  pub last_used_y: f32,

  pub offset_z: Option<i16>,
}

impl DatabaseEntry for Tray {
  const PARTITION: &'static str = "tray";

  fn get_id(&self) -> uuid::Uuid {
    self.id
  }

  fn set_id(&mut self, id: uuid::Uuid) {
    self.id = id;
  }

  fn image_refs(&mut self) -> Vec<&mut ImageRef> {
    let mut refs = Vec::new();
    if let Some(ref mut image) = self.slot_empty_image {
      refs.push(image);
    }
    if let Some(ref mut image) = self.slot_filled_image {
      refs.push(image);
    }
    refs
  }
}

make_routes!(Tray);
