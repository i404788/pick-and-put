use super::Align;
use crate::CameraSide;

pub fn nearest_camera_head(head_x: f64, head_y: f64, x: f64, y: f64) -> (Align, CameraSide) {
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
pub const CAMERA_LEFT_OFFSET: (f64, f64) = (118.5, 0.0);
pub const CAMERA_RIGHT_OFFSET: (f64, f64) = (-120.5, 0.3);
use crate::position::{CAM_BACK, CAM_FRONT};

pub fn nearest_camera_frame(head_x: f64, head_y: f64) -> CameraSide {
  if (head_x - CAM_BACK.0).powf(2.) + (head_y - CAM_BACK.1).powf(2.)
    < (head_x - CAM_FRONT.0).powf(2.) + (head_y - CAM_FRONT.1).powf(2.)
  {
    CameraSide::Back
  } else {
    CameraSide::Front
  }
}
