use super::Align;
use crate::CameraSide;

pub fn nearest_camera_head(head_x: f32, head_y: f32, x: f32, y: f32) -> (Align, CameraSide) {
  if x < 125.0 {
    (Align::CamLeft, CameraSide::Left)
  } else if x > (600.0 - 125.0) {
    (Align::CamRight, CameraSide::Right)
  } else if (head_x - CAMERA_LEFT_OFFSET.0 - x).powf(2.)
    + (head_y - CAMERA_LEFT_OFFSET.1 - y).powf(2.)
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

pub fn nearest_camera_frame(head_x: f32, head_y: f32) -> CameraSide {
  if (head_x - CAM_BACK.0).powf(2.) + (head_y - CAM_BACK.1).powf(2.)
    < (head_x - CAM_FRONT.0).powf(2.) + (head_y - CAM_FRONT.1).powf(2.)
  {
    CameraSide::Back
  } else {
    CameraSide::Front
  }
}
