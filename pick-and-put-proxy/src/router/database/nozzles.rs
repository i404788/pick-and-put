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

  fn image_refs<'a>(&'a mut self) -> impl Iterator<Item = &'a mut ImageRef> {
    std::iter::once(&mut self.image)
  }
}

// impl_serialization!(Nozzle);
// // impl_database!(trait Nozzle {
// //   partition: "nozzles",
// //   fn_name: nozzle,
// //   before_save: {
// //     image_save(&mut value.image)
// //   },
// // });

// impl_database!(trait Nozzle {
//   partition: "nozzles",
//   fn_name: nozzle,
//   before_put_fn: before_put,
//   after_rm_fn: after_rm,
// });

// pub fn before_put(value: &mut Nozzle) -> crate::Result<()> {
//   image_persist(&mut value.image)?;
//   Ok(())
// }

// pub fn after_rm(value: &Nozzle) -> crate::Result<()> {
//   image_remove(&value.image)?;
//   Ok(())
// }
