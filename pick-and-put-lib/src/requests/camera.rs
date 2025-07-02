#[derive(Debug, Clone, Copy, serde::Deserialize, serde::Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub enum CameraSide {
  Left,
  Right,
  Front,
  Back,
}

#[derive(Debug, Clone, serde::Deserialize, serde::Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub struct CameraCapture {
  pub side: CameraSide,
  pub brightness_prec: f32,
  pub flash_inner: bool,
  pub flash_middle: bool,
  pub flash_outer: bool,
}

impl From<CameraCapture> for super::Request {
  fn from(val: CameraCapture) -> Self {
    Self::CameraCapture(val)
  }
}

#[derive(Debug, Clone, serde::Deserialize, serde::Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub struct CameraCaptureNozzles {
  pub nozzle_ids: Vec<u8>,
  pub args: CameraCapture,
}

impl From<CameraCaptureNozzles> for super::Request {
  fn from(val: CameraCaptureNozzles) -> Self {
    Self::CameraCaptureNozzles(val)
  }
}
