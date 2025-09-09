use crate::ensure;

/// Lets say you want to set the nozzle to x
/// This function returns the x when nozzle applied to it
pub fn nozzle_offset_xy(x: f32, y: f32, nozzle_id: u8) -> crate::Result<(f32, f32)> {
  ensure!(ARG, (1..=8).contains(&nozzle_id), "Nozzle ID must be 1-8");
  let offsets = super::offset_nozzles::OffsetNozzles::get();
  let offset = offsets.nozzles[nozzle_id as usize - 1];

  Ok((x + offset.x, y + offset.y))
}

// The align offsets for the cameras as seen from the head center
pub const CAMERA_LEFT_OFFSET: (f32, f32) = (118.5, 0.0);
pub const CAMERA_RIGHT_OFFSET: (f32, f32) = (-120.5, 0.3);
