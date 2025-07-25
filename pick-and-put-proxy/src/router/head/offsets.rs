use crate::ensure;

// 6.57501;

const NOZZLE_1_X: f32 = 94.0;
const NOZZLE_OFFSET: f32 = 21.0;

/// Lets say you want to set the nozzle to x
/// This function returns the x when nozzle applied to it
pub fn nozzle_offset_x(x: f32, nozzle_id: u8) -> crate::Result<f32> {
  ensure!(ARG, (1..=8).contains(&nozzle_id), "Nozzle ID must be 1-8");
  let offset = NOZZLE_1_X - NOZZLE_OFFSET * (nozzle_id - 1) as f32;

  Ok(x + offset)
}

// The align offsets for the cameras as seen from the head center
pub const CAMERA_LEFT_OFFSET_X: f32 = -137.642;
pub const CAMERA_RIGHT_OFFSET_X: f32 = 100.348;

const FEEDER_BACK_POS: (f32, f32) = (-88.0, 513.0);
const FEEDER_FRONT_POS: (f32, f32) = (-88.0, 7.5);
const FEEDER_OFFSET: f32 = 21.0;

pub fn feeder_location(feeder_id: u32) -> crate::Result<(f32, f32)> {
  ensure!(ARG, (1..=66).contains(&feeder_id), "Feeder ID must be 1-66");
  // This is a placeholder implementation. The actual logic to determine the position
  // based on the feeder ID should be implemented here.
  let (x, y) = match feeder_id {
    1..=33 => FEEDER_FRONT_POS,
    34..=66 => FEEDER_BACK_POS,
    _ => unreachable!(),
  };

  let offset_x = x - FEEDER_OFFSET * (feeder_id - 1) as f32;
  Ok((offset_x, y))
}
