use protocol::neoden_k1830::camera::Camera;

#[qubit::ts]
#[derive(Default, Debug, Clone, Copy, serde::Deserialize, serde::Serialize)]
pub enum CameraSide {
  #[default]
  Right,
  Left,
  Front,
  Back,
}

impl CameraSide {
  pub fn image_max_size(self) -> f32 {
    Camera::from(self.clone()).max_size() as f32
  }
}

impl From<CameraSide> for Camera {
  fn from(value: CameraSide) -> Self {
    match value {
      CameraSide::Right => Camera::Right,
      CameraSide::Left => Camera::Left,
      CameraSide::Front => Camera::Front,
      CameraSide::Back => Camera::Back,
    }
  }
}

#[qubit::ts(optional_fields)]
#[derive(Default, Debug, Clone, Copy, serde::Deserialize, serde::Serialize, facet::Facet)]
pub struct CaptureArgs {
  pub brightness_prec: Option<f32>,
  pub flash_inner: Option<bool>,
  pub flash_middle: Option<bool>,
  pub flash_outer: Option<bool>,
  pub z_offset: Option<f32>,
  pub force_size: Option<usize>,
}

impl CaptureArgs {
  pub fn flash() -> Self {
    Self {
      flash_inner: Some(true),
      flash_middle: Some(true),
      flash_outer: Some(true),
      ..Default::default()
    }
  }

  pub fn no_flash() -> Self {
    Self {
      flash_inner: Some(false),
      flash_middle: Some(false),
      flash_outer: Some(false),
      ..Default::default()
    }
  }

  pub fn with_brightness(self, brightness: f32) -> Self {
    Self {
      brightness_prec: Some(brightness),
      ..self
    }
  }

  #[inline(always)]
  pub fn brightness(&self) -> f32 {
    self.brightness_prec.unwrap_or(0.4)
  }

  #[inline(always)]
  pub fn flashes(&self) -> (bool, bool, bool) {
    (
      self.flash_outer.unwrap_or(false),
      self.flash_middle.unwrap_or(true),
      self.flash_inner.unwrap_or(false),
    )
  }
}
