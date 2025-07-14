use pick_and_put_lib::PnpError;

use crate::ensure;

const NOZZLE_1_X: f32 = 94.0;
const NOZZLE_OFFSET: f32 = 21.0;

pub fn nozzle_offset_x(x: f32, nozzle_id: u8) -> Result<f32, PnpError> {
  ensure!(ARG, (1..=8).contains(&nozzle_id), "Nozzle ID must be 1-8");
  let offset = NOZZLE_1_X - NOZZLE_OFFSET * (nozzle_id - 1) as f32;

  Ok(x + offset)
}

pub const BACK_CAM_POS: (f32, f32) = (300.0, 515.0);

pub fn feeder_offset_x(x: f32, feeder_id: u32) -> f32 {
  // This is a placeholder implementation. The actual logic to determine the position
  // based on the feeder ID should be implemented here.
  x + (feeder_id as f32 * 10.0) // Example offset logic
}
