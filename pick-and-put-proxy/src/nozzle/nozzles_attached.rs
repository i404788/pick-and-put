use std::collections::BTreeMap;

#[qubit::ts]
#[derive(Debug, Clone, serde::Deserialize, serde::Serialize)]
pub struct NozzlesAttached {
  #[ts(as = "BTreeMap<u8, String>")]
  pub nozzles: BTreeMap<u8, ulid::Ulid>,
}

impl NozzlesAttached {
  const KEY: &str = "nozzles_attached";

  pub fn get() -> Self {
    let slice = crate::keyspace::get_singleton_partition()
      .get(Self::KEY)
      .expect("Could not get nozzles attached");

    if let Some(bytes) = slice {
      crate::keyspace::deserialize(&bytes).expect("Could not deserialize nozzles attached")
    } else {
      Self {
        nozzles: BTreeMap::new(),
      }
    }
  }

  pub fn insert(&mut self, id: u8, nozzle_def_id: ulid::Ulid) {
    self.nozzles.insert(id, nozzle_def_id);
  }

  pub fn clear(&mut self, id: u8) {
    self.nozzles.remove(&id);
  }

  pub fn save(&self) {
    let slice = crate::keyspace::serialize(self).expect("Could not serialize nozzles attached");
    crate::keyspace::get_singleton_partition()
      .insert(Self::KEY, slice)
      .expect("Could not save nozzles attached");
  }
}
