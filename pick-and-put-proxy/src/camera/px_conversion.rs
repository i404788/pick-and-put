// If image size is 300 (left and right). 200 px is 8mm
// If image size is 480 (back and front). 187 px is 8mm
pub fn px_to_mm(px: f32, side: super::CameraSide) -> f32 {
  match side {
    // TODO: Find out if it's (0.02 which works) or (0.04 which has been calculated)
    super::CameraSide::Left | super::CameraSide::Right => px * 0.02, // 200 px on the Left Cam is 8mm

    // 467px is 10mm
    // So 1px is 0.0214132762313mm
    super::CameraSide::Front | super::CameraSide::Back => px * 0.021_413_276,
  }
}

pub fn mm_to_px(mm: f32, side: super::CameraSide) -> f32 {
  match side {
    // TODO: Find out if it's (0.02 which works) or (0.04 which has been calculated)
    super::CameraSide::Left | super::CameraSide::Right => mm / 0.02, // 200 px on the Left Cam is 8mm

    // 467px is 10mm
    // So 1px is 0.0214132762313mm
    super::CameraSide::Front | super::CameraSide::Back => mm / 0.021_413_276,
  }
}

pub mod routes {
  /// If image size is 300 (left and right). 200 px is 8mm
  /// If image size is 480 (back and front). 187 px is 8mm
  #[qubit::handler(query, name = "pxToMm")]
  pub fn px_to_mm(_ctx: crate::RouteCtx, px: f32, side: crate::CameraSide) -> f32 {
    super::px_to_mm(px, side)
  }
}
