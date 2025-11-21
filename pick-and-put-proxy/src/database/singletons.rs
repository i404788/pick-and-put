use crate::{database::Singletons, head::NOZZLE_COUNT};
use feox_db::Table;
use std::collections::BTreeMap;

pub trait SingletonModel: Clone + serde::de::DeserializeOwned + serde::Serialize + Default {
  const KEY: &str;

  fn load() -> Self {
    let table = Table::<Singletons<Self>>::new();
    if let Some(entry) = table
      .get_maybe(Self::KEY.to_string())
      .expect("Failure while getting offsets to head from db")
    {
      entry.unarchived().unwrap().data
    } else {
      Self::default()
    }
  }

  fn save(&self) {
    let table = Table::<Singletons<Self>>::new();
    let entry = Singletons { data: self.clone() };
    table
      .set_one(Self::KEY.to_string(), &entry)
      .expect("Failure while saving offsets to head")
  }
}

#[derive(Default, Debug, Clone, Copy, serde::Deserialize, serde::Serialize)]
pub struct OffsetToHead {
  /// The X offset oposed to the head center
  pub x: f64,
  /// The Y offset oposed to the head center
  pub y: f64,
}

#[derive(Debug, Clone, Copy, serde::Deserialize, serde::Serialize)]
pub struct OffsetsToHead {
  pub nozzles: [OffsetToHead; NOZZLE_COUNT],
  pub camera_left: OffsetToHead,
  pub camera_right: OffsetToHead,
}

impl Default for OffsetsToHead {
  fn default() -> Self {
    Self {
      nozzles: [OffsetToHead { x: 0.0, y: 0.0 }; NOZZLE_COUNT],
      camera_left: OffsetToHead {
        x: -Self::DEFAULT_CAMERA_X,
        y: 0.0,
      },
      camera_right: OffsetToHead {
        x: Self::DEFAULT_CAMERA_X,
        y: 0.0,
      },
    }
  }
}

impl SingletonModel for OffsetsToHead {
  const KEY: &str = "offsets_to_head";
}

impl OffsetsToHead {
  pub const DEFAULT_NOZZLE_X: f64 = -21.0;
  pub const DEFAULT_CAMERA_X: f64 = 118.5;

  pub fn set_nozzle(&mut self, id: usize, x: f64, y: f64) {
    self.nozzles[id - 1] = OffsetToHead { x, y };
  }

  pub fn set_camera_left(&mut self, x: f64, y: f64) {
    self.camera_left = OffsetToHead { x, y };
  }

  pub fn set_camera_right(&mut self, x: f64, y: f64) {
    self.camera_right = OffsetToHead { x, y };
  }
}

#[qubit::ts]
#[derive(Debug, Clone, Default, serde::Deserialize, serde::Serialize)]
pub struct NozzlesAttached {
  #[ts(as = "BTreeMap<u8, String>")]
  pub nozzles: BTreeMap<u8, ulid::Ulid>,
}

impl NozzlesAttached {
  pub fn insert(&mut self, id: u8, nozzle_def_id: ulid::Ulid) {
    self.nozzles.insert(id, nozzle_def_id);
  }

  pub fn clear(&mut self, id: u8) {
    self.nozzles.remove(&id);
  }
}

impl SingletonModel for NozzlesAttached {
  const KEY: &str = "nozzles_attached";
}
