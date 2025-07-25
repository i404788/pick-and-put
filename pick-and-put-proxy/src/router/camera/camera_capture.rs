#[qubit::ts]
#[derive(Debug, Clone, Copy, serde::Deserialize, serde::Serialize)]
pub enum CameraSide {
  Left,
  Right,
  Front,
  Back,
}

#[qubit::ts]
#[derive(Debug, Clone, Copy, serde::Deserialize, serde::Serialize)]
pub struct CaptureArgs {
  pub side: CameraSide,
  pub brightness_prec: f32,
  pub flash_inner: bool,
  pub flash_middle: bool,
  pub flash_outer: bool,
}

impl CaptureArgs {
  pub fn flash(side: CameraSide) -> Self {
    Self {
      side,
      flash_inner: true,
      flash_middle: true,
      flash_outer: true,
      ..Default::default()
    }
  }

  pub fn no_flash(side: CameraSide) -> Self {
    Self {
      side,
      flash_inner: false,
      flash_middle: false,
      flash_outer: false,
      ..Default::default()
    }
  }
}

impl Default for CaptureArgs {
  fn default() -> Self {
    Self {
      brightness_prec: 0.6,
      flash_inner: false,
      flash_middle: false,
      flash_outer: false,
      side: CameraSide::Left,
    }
  }
}
