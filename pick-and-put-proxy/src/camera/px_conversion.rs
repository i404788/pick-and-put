const HEAD_UNIT: f32 = 0.02;
const FRAME_UNIT: f32 = 0.021_413_276;

pub fn px_to_mm(px: f32, side: super::CameraSide) -> f32 {
  match side {
    // TODO: Find out if it's (0.02 which works) or (0.04 which has been calculated)
    super::CameraSide::Left | super::CameraSide::Right => px * HEAD_UNIT, // 200 px on the Left Cam is 8mm

    // 467px is 10mm
    // So 1px is 0.0214132762313mm
    super::CameraSide::Front | super::CameraSide::Back => px * FRAME_UNIT,
  }
}

pub fn mm_to_px(mm: f32, side: super::CameraSide) -> f32 {
  match side {
    // TODO: Find out if it's (0.02 which works) or (0.04 which has been calculated)
    super::CameraSide::Left | super::CameraSide::Right => mm / HEAD_UNIT, // 200 px on the Left Cam is 8mm

    // 467px is 10mm
    // So 1px is 0.0214132762313mm
    super::CameraSide::Front | super::CameraSide::Back => mm / FRAME_UNIT,
  }
}

pub mod routes {
  #[qubit::handler(query, name = "pxToMm")]
  pub fn px_to_mm(_ctx: crate::RouteCtx, px: f32, side: crate::CameraSide) -> f32 {
    super::px_to_mm(px, side)
  }
}
