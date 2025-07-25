#[qubit::ts]
#[derive(Default, Debug, Clone, Copy, serde::Deserialize, serde::Serialize)]
pub enum CameraSide {
  #[default]
  Right,
  Left,
  Front,
  Back,
}

#[qubit::ts(optional_fields)]
#[derive(Default, Debug, Clone, Copy, serde::Deserialize, serde::Serialize)]
pub struct CaptureArgs {
  pub side: CameraSide,
  pub brightness_prec: Option<f32>,
  pub flash_inner: Option<bool>,
  pub flash_middle: Option<bool>,
  pub flash_outer: Option<bool>,
}

impl CaptureArgs {
  pub fn flash(side: CameraSide) -> Self {
    Self {
      side,
      flash_inner: Some(true),
      flash_middle: Some(true),
      flash_outer: Some(true),
      ..Default::default()
    }
  }

  pub fn no_flash(side: CameraSide) -> Self {
    Self {
      side,
      ..Default::default()
    }
  }

  pub fn brightness(&self) -> f32 {
    self.brightness_prec.unwrap_or(0.6)
  }
}
