// If image size is 300 (left and right). 200 px is 8mm
// If image size is 480 (back and front). 187 px is 8mm
pub fn px_to_mm(px: f32, side: super::CameraSide) -> f32 {
  match side {
    super::CameraSide::Left | super::CameraSide::Right => px * 0.04, // 200 px on the Left Cam is 8mm
    super::CameraSide::Front | super::CameraSide::Back => px * 0.04278, // 187 px on the Back Cam is 8mm
  }
}
