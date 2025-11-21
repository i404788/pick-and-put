pub(crate) mod comp_def;
pub(crate) mod feeder;
pub(crate) mod image_entry;
pub(crate) mod nozzle_def;
pub(crate) mod program_def;
pub(crate) mod singletons;
pub(crate) mod tray;

pub use comp_def::*;
pub use feeder::*;
pub use image_entry::*;
pub use nozzle_def::*;
pub use program_def::*;
pub use singletons::*;
pub use tray::*;

use feox_db::DatabaseModel;
use serde::{Serialize, de::DeserializeOwned};
use std::path::Path;
pub use ulid::Ulid;

#[derive(serde::Serialize, serde::Deserialize, facet::Facet)]
pub struct Singletons<T> {
  #[serde(bound(deserialize = "T: serde::Deserialize<'de>"))]
  pub data: T,
}

impl<T: serde::Serialize + for<'a> serde::Deserialize<'a>> DatabaseModel for Singletons<T> {
  fn partition() -> &'static str {
    "singletons"
  }
}

pub fn router() -> ::qubit::Router<()> {
  ::qubit::Router::new()
    .nest("compDefs", comp_def::router())
    .nest("nozzleDefs", nozzle_def::router())
    .nest("programDefs", program_def::router())
    .nest("images", image_entry::router())
    .nest("trays", tray::router())
    .nest("feeders", feeder::router())
}

pub fn dump_singleton<T: SingletonModel>(dir: &Path) {
  let v = T::load();
  let file =
    std::fs::File::create(dir.join(format!("{}.json", T::KEY))).expect("Could not create file!");
  println!("Dumped singleton {}", T::KEY);
  serde_json::to_writer(file, &v).unwrap();
}

pub fn restore_singleton<T: SingletonModel>(dir: &Path) {
  let path = dir.join(format!("{}.json", T::KEY));
  let file = std::fs::File::open(path).expect("Could not create file!");
  let data: T = serde_json::from_reader(file).unwrap();
  data.save();
  println!("Restored singleton {}", T::KEY);
}

// TODO: convert to facet-json?
pub fn dump_to<T: DatabaseModel + Serialize>(dir: &Path) {
  let table = feox_db::Table::<T>::new();

  if table.is_empty().unwrap() {
    println!("table {} empty, skipping", T::partition());
    return;
  }

  println!("Starting dump {}", T::partition());
  println!("approx len: {}", table.approx_len());
  println!("len: {}", table.len().unwrap());

  let dump: Vec<_> = table
    .iter()
    .map(|v| {
      (
        ulid::Ulid::try_from(v.key.clone()).unwrap(),
        v.unarchived().unwrap(),
      )
    })
    .collect();
  let partition = <T as feox_db::DatabaseModel>::partition();
  let file =
    std::fs::File::create(dir.join(format!("{}.json", partition))).expect("Could not create file!");
  println!("Dumped {}", partition);
  serde_json::to_writer(file, &dump).unwrap();
}

pub fn restore_from<T: DatabaseModel + DeserializeOwned>(dir: &Path, clear: bool) {
  let table = feox_db::Table::<T>::new();
  let partition = <T as feox_db::DatabaseModel>::partition();

  let file_path = dir.join(format!("{}.json", partition));
  if !file_path.exists() {
    println!("{:?} doesn't exist, skipping", file_path);
    return;
  }

  println!("Restoring path: {file_path:?}");
  let file = std::fs::File::open(file_path).expect("Could not create file!");

  let data: Vec<(Ulid, T)> = serde_json::from_reader(file).unwrap();
  let data_len = data.len();

  if clear {
    let table = table
      .clear(Some(data.into_iter().map(|v| (v.0, v.1))))
      .unwrap();
    println!("Approx len: {}", table.approx_len());
  } else {
    for entry in &data {
      table.set_one(entry.0, &entry.1).unwrap();
    }
  }

  println!("Restored {partition}, {} records", data_len);
}
