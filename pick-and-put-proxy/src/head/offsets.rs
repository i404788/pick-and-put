use crate::ensure;

// 6.57501;

// const NOZZLE_1_X: f32 = 89.5;
// const NOZZLE_1_X: f32 = 90.0;
const NOZZLE_OFFSET: f32 = 21.0;

/// Lets say you want to set the nozzle to x
/// This function returns the x when nozzle applied to it
pub fn nozzle_offset_xy(x: f32, y: f32, nozzle_id: u8) -> crate::Result<(f32, f32)> {
  ensure!(ARG, (1..=8).contains(&nozzle_id), "Nozzle ID must be 1-8");

  // let offset_x = match nozzle_id {
  //   1 => 75.25,
  //   2 => 53.25,
  //   3 => 31.75,
  //   4 => 10.25,
  //   5 => -10.25,
  //   6 => -31.75,
  //   7 => -53.25,
  //   8 => -75.25,
  //   _ => unreachable!(),
  // };

  let offset_x = match nozzle_id {
    1 => 73.6,
    2 => 52.0,
    3 => 31.0,
    4 => 10.55,
    5 => -11.0,
    6 => -31.75,
    7 => -52.0,
    8 => -73.75,
    _ => unreachable!(),
  };

  Ok((x + offset_x, y + 0.45))
}

// The align offsets for the cameras as seen from the head center
pub const CAMERA_LEFT_OFFSET: (f32, f32) = (118.5, 0.0);
pub const CAMERA_RIGHT_OFFSET: (f32, f32) = (-120.5, 0.3);
