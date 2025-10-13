use crate::{CameraSide, ensure};

use super::Align;

/// Lets say you want to set the nozzle to x
/// This function returns the x when nozzle applied to it
pub fn nozzle_offset_xy(x: f32, y: f32, nozzle_id: u8) -> crate::Result<(f32, f32)> {
  ensure!(ARG, (1..=8).contains(&nozzle_id), "Nozzle ID must be 1-8");
  let offsets = super::offset_nozzles::OffsetsToHead::load();
  let offset = offsets.nozzles[nozzle_id as usize - 1];

  Ok((x + offset.x, y + offset.y))
}

pub fn closest_head_camera(head_x: f32, head_y: f32, x: f32, y: f32) -> (Align, CameraSide) {
  if (head_x - CAMERA_LEFT_OFFSET.0 - x).powf(2.) + (head_y - CAMERA_LEFT_OFFSET.1 - y).powf(2.)
    < (head_x - CAMERA_RIGHT_OFFSET.0 - x).powf(2.) + (head_y - CAMERA_RIGHT_OFFSET.1 - y).powf(2.)
  {
    (Align::CamLeft, CameraSide::Left)
  } else {
    (Align::CamRight, CameraSide::Right)
  }
}

// The align offsets for the cameras as seen from the head center
pub const CAMERA_LEFT_OFFSET: (f32, f32) = (118.5, 0.0);
pub const CAMERA_RIGHT_OFFSET: (f32, f32) = (-120.5, 0.3);
pub const CAM_FRONT: (f32, f32) = (319.0, 7.3);
pub const CAM_BACK: (f32, f32) = (320.45, 514.8);

pub fn nearest_frame_camera(head_x: f32, head_y: f32) -> CameraSide {
  if (head_x - CAM_BACK.0).powf(2.) + (head_y - CAM_BACK.1).powf(2.)
    < (head_x - CAM_FRONT.0).powf(2.) + (head_y - CAM_FRONT.1).powf(2.)
  {
    CameraSide::Back
  } else {
    CameraSide::Front
  }
}
