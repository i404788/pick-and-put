use crate::ensure;

// 6.57501;

// const NOZZLE_1_X: f32 = 89.5;
// const NOZZLE_1_X: f32 = 90.0;
const NOZZLE_OFFSET: f32 = 21.0;

/// Lets say you want to set the nozzle to x
/// This function returns the x when nozzle applied to it
pub fn nozzle_offset_x(x: f32, nozzle_id: u8) -> crate::Result<f32> {
  ensure!(ARG, (1..=8).contains(&nozzle_id), "Nozzle ID must be 1-8");

  let offset = match nozzle_id {
    id if id <= 4 => (5 - id) as f32 * NOZZLE_OFFSET,
    id if id >= 5 => (id - 4) as f32 * -NOZZLE_OFFSET,
    _ => unreachable!(),
  };

  dbg!(x + offset);

  Ok(x + offset - (NOZZLE_OFFSET / 2.0))
}

// The align offsets for the cameras as seen from the head center
pub const CAMERA_LEFT_OFFSET_X: f32 = -118.142;
pub const CAMERA_RIGHT_OFFSET_X: f32 = 124.248;

const FEEDER_BACK_POS: (f32, f32) = (-67.587, 513.0);
const FEEDER_FRONT_POS: (f32, f32) = (-67.587, 11.331);
const FEEDER_OFFSET: f32 = 21.0;

pub fn feeder_location(feeder_id: u8) -> crate::Result<(f32, f32)> {
  ensure!(ARG, (1..=66).contains(&feeder_id), "Feeder ID must be 1-66");
  // This is a placeholder implementation. The actual logic to determine the position
  // based on the feeder ID should be implemented here.
  let (x, y) = match feeder_id {
    1..=33 => FEEDER_FRONT_POS,
    34..=66 => FEEDER_BACK_POS,
    _ => unreachable!(),
  };

  let offset_x = x + FEEDER_OFFSET * (feeder_id - 1) as f32;
  Ok((offset_x, y))
}
