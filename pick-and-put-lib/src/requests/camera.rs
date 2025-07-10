#[derive(Debug, Clone, Copy, serde::Deserialize, serde::Serialize)]
#[cfg_attr(feature = "wasm", wasm_bindgen::prelude::wasm_bindgen)]
pub enum CameraSide {
  Left,
  Right,
  Front,
  Back,
}

#[derive(Debug, Clone, Copy, serde::Deserialize, serde::Serialize)]
#[cfg_attr(feature = "wasm", wasm_bindgen::prelude::wasm_bindgen)]
pub struct CameraCapture {
  pub side: CameraSide,
  pub brightness_prec: f32,
  pub flash_inner: bool,
  pub flash_middle: bool,
  pub flash_outer: bool,
}

#[cfg_attr(feature = "wasm", wasm_bindgen::prelude::wasm_bindgen)]
impl CameraCapture {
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

impl Default for CameraCapture {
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

#[derive(Debug, Clone, Copy, serde::Deserialize, serde::Serialize)]
#[cfg_attr(feature = "wasm", wasm_bindgen::prelude::wasm_bindgen)]
pub struct CameraCaptureAllNozzles {
  pub args: CameraCapture,
}

#[derive(Debug, Clone, Copy, serde::Deserialize, serde::Serialize)]
#[cfg_attr(feature = "wasm", wasm_bindgen::prelude::wasm_bindgen)]
pub struct CameraCaptureFeeder {
  pub feeder_id: u32,
  pub args: CameraCapture,
}

#[derive(Debug, Clone, Copy, serde::Deserialize, serde::Serialize)]
#[cfg_attr(feature = "wasm", wasm_bindgen::prelude::wasm_bindgen)]
pub struct CameraCaptureAllFeederQr {
  pub args: CameraCapture,
}
