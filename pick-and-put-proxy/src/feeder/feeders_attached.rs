use std::collections::BTreeMap;

#[qubit::ts]
#[derive(Debug, Clone, serde::Deserialize, serde::Serialize)]
pub struct FeedersAttached {
  #[ts(as = "BTreeMap<u8, (String, Option<String>)>")]
  pub feeders: BTreeMap<u8, (ulid::Ulid, Option<String>)>,
}

impl FeedersAttached {
  const KEY: &str = "feeders_attached";

  pub fn get() -> Self {
    let slice = crate::keyspace::get_singleton_partition()
      .get(Self::KEY)
      .expect("Could not get feeders attached");

    if let Some(bytes) = slice {
      crate::keyspace::deserialize(&bytes).expect("Could not deserialize feeders attached")
    } else {
      Self {
        feeders: BTreeMap::new(),
      }
    }
  }

  pub fn insert(&mut self, id: u8, comp_def_id: ulid::Ulid, value: Option<String>) {
    self.feeders.insert(id, (comp_def_id, value));
  }

  pub fn clear(&mut self, id: u8) {
    self.feeders.remove(&id);
  }

  pub fn save(&self) {
    let slice = crate::keyspace::serialize(self).expect("Could not serialize feeders attached");
    crate::keyspace::get_singleton_partition()
      .insert(Self::KEY, slice)
      .expect("Could not save feeders attached");
  }
}
