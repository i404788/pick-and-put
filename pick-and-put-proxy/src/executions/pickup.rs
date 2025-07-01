use pick_and_put_lib::PnpError;

use crate::ensure;

pub const NOZZLE_OFFSET: f32 = 30.0;
pub fn nozzle_offset_x(x: f32, nozzle_id: u8) -> Result<f32, PnpError> {
  ensure!(ARG, nozzle_id < 8, "Nozzle ID must be 0-7");
  Ok(x - NOZZLE_OFFSET * (nozzle_id as f32 - 8.0))
}
