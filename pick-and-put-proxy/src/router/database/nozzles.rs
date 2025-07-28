use crate::make_routes;
use crate::router::{database::DatabaseEntry, images::ImageRef};

#[qubit::ts(optional_fields)]
#[derive(Debug, Clone, serde::Deserialize, serde::Serialize)]
pub struct Nozzle {
  pub id: uuid::Uuid,
  pub name: String,
  pub image: ImageRef,
}

impl DatabaseEntry for Nozzle {
  const PARTITION: &'static str = "nozzles";

  fn get_id(&self) -> uuid::Uuid {
    self.id
  }

  fn set_id(&mut self, id: uuid::Uuid) {
    self.id = id;
  }

  fn image_refs<'a>(&'a mut self) -> Vec<&'a mut ImageRef> {
    vec![&mut self.image]
  }
}

make_routes!(Nozzle);
