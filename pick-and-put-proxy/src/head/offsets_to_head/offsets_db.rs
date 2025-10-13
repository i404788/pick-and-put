use crate::head::NOZZLE_COUNT;

#[derive(Default, Debug, Clone, Copy, serde::Deserialize, serde::Serialize)]
pub struct OffsetToHead {
  /// The X offset oposed to the head center
  pub x: f32,
  /// The Y offset oposed to the head center
  pub y: f32,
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

impl OffsetsToHead {
  const KEY: &str = "offset_nozzles";

  pub const DEFAULT_NOZZLE_X: f32 = -21.0;
  pub const DEFAULT_CAMERA_X: f32 = 118.5;

  pub fn load() -> Self {
    let slice = crate::keyspace::get_singleton_partition()
      .get(Self::KEY)
      .expect("Could not get feeders attached");

    if let Some(bytes) = slice {
      crate::keyspace::deserialize(&bytes).expect("Could not deserialize feeders attached")
    } else {
      Self::default()
    }
  }

  pub fn set_nozzle(&mut self, id: usize, x: f32, y: f32) {
    self.nozzles[id - 1] = OffsetToHead { x, y };
  }

  pub fn set_camera_left(&mut self, x: f32, y: f32) {
    self.camera_left = OffsetToHead { x, y };
  }

  pub fn set_camera_right(&mut self, x: f32, y: f32) {
    self.camera_right = OffsetToHead { x, y };
  }

  pub fn save(&self) {
    let slice = crate::keyspace::serialize(self).expect("Could not serialize feeders attached");
    crate::keyspace::get_singleton_partition()
      .insert(Self::KEY, slice)
      .expect("Could not save feeders attached");
  }
}
