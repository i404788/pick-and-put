use pick_and_put_lib::computer_vision::find_nozzle;

use crate::{
  head::{NOZZLE_COUNT, get_moveman},
  nozzle::get_nozzleman,
};

#[derive(Default, Debug, Clone, Copy, serde::Deserialize, serde::Serialize)]
pub struct OffsetNozzle {
  /// The X offset oposed to the head center
  pub x: f32,
  /// The Y offset oposed to the head center
  pub y: f32,
}

#[derive(Default, Debug, Clone, Copy, serde::Deserialize, serde::Serialize)]
pub struct OffsetNozzles {
  pub nozzles: [OffsetNozzle; super::NOZZLE_COUNT],
}

impl OffsetNozzles {
  const KEY: &str = "offset_nozzles";

  pub fn get() -> Self {
    let slice = crate::keyspace::get_singleton_partition()
      .get(Self::KEY)
      .expect("Could not get feeders attached");

    if let Some(bytes) = slice {
      crate::keyspace::deserialize(&bytes).expect("Could not deserialize feeders attached")
    } else {
      Self::default()
    }
  }

  pub fn set(&mut self, id: usize, x: f32, y: f32) {
    self.nozzles[id] = OffsetNozzle { x, y };
  }

  pub fn save(&self) {
    let slice = crate::keyspace::serialize(self).expect("Could not serialize feeders attached");
    crate::keyspace::get_singleton_partition()
      .insert(Self::KEY, slice)
      .expect("Could not save feeders attached");
  }
}

/// The expected offset per nozzle
const EXPECTED_OFFSET_X: f32 = 21.0;

pub async fn scan_offset_nozzles() -> crate::Result<()> {
  use crate::camera::{CameraSide, CaptureArgs, capture};
  use crate::head::{HeadMoveTo, move_wait};

  let nozzleman = get_nozzleman();
  let moveman = get_moveman();

  for nozzle_id in 0..NOZZLE_COUNT {
    let offset = EXPECTED_OFFSET_X * nozzle_id as f32;
    move_wait(HeadMoveTo::new(
      319.0 - offset,
      7.0 + 0.45, // Nozzle offset y
      crate::head::Align::Center,
    ))
    .await?;

    let image = capture(CameraSide::Front, &CaptureArgs::flash()).await?;
    // find_nozzle(image)
    todo!();
  }
  Ok(())
}
