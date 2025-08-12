use crate::ensure;

// 6.57501;

// const NOZZLE_1_X: f32 = 89.5;
// const NOZZLE_1_X: f32 = 90.0;
const NOZZLE_OFFSET: f32 = 21.0;

/// Lets say you want to set the nozzle to x
/// This function returns the x when nozzle applied to it
pub fn nozzle_offset_xy(x: f32, y: f32, nozzle_id: u8) -> crate::Result<(f32, f32)> {
  ensure!(ARG, (1..=8).contains(&nozzle_id), "Nozzle ID must be 1-8");

  let offset = match nozzle_id {
    id if id <= 4 => (5 - id) as f32 * NOZZLE_OFFSET,
    id if id >= 5 => (id - 4) as f32 * -NOZZLE_OFFSET,
    _ => unreachable!(),
  };

  dbg!(x + offset);

  Ok((x + offset - (NOZZLE_OFFSET / 2.0), y + 0.5))
}

// The align offsets for the cameras as seen from the head center
pub const CAMERA_LEFT_OFFSET_X: f32 = -118.5;
pub const CAMERA_RIGHT_OFFSET_X: f32 = 124.248;
