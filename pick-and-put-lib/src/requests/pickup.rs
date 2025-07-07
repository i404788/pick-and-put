#[derive(Clone, Debug, serde::Deserialize, serde::Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub struct PickUpFeeder {
  pub nozzle_id: u8,
  pub feeder_id: u8,
  pub offset_x: f32,
  pub offset_y: f32,
  pub nozzle_up_speed: u8,
  pub nozzle_down_speed: u8,
}

impl PickUpFeeder {
  pub fn new(nozzle_id: u8, feeder_id: u8) -> Self {
    Self {
      nozzle_id,
      feeder_id,
      ..Default::default()
    }
  }
}

impl Default for PickUpFeeder {
  fn default() -> Self {
    Self {
      nozzle_id: 0,
      feeder_id: 0,
      offset_x: 0.0,
      offset_y: 0.0,
      nozzle_up_speed: 100,
      nozzle_down_speed: 80,
    }
  }
}

impl From<PickUpFeeder> for super::Request {
  fn from(val: PickUpFeeder) -> Self {
    Self::PickUpFeeder(val)
  }
}

#[derive(Clone, Debug, serde::Deserialize, serde::Serialize)]
pub struct PickUpPosition {
  pub nozzle_id: u8,
  pub x: f32,
  pub y: f32,
  pub nozzle_up_speed: u8,
  pub nozzle_down_speed: u8,
}

impl PickUpPosition {
  pub fn new(nozzle_id: u8, x: f32, y: f32) -> Self {
    Self {
      nozzle_id,
      x,
      y,
      ..Default::default()
    }
  }
}

impl Default for PickUpPosition {
  fn default() -> Self {
    Self {
      x: 0.0,
      y: 0.0,
      nozzle_id: 0,
      nozzle_up_speed: 100,
      nozzle_down_speed: 80,
    }
  }
}

impl From<PickUpPosition> for super::Request {
  fn from(val: PickUpPosition) -> Self {
    Self::PickUpPosition(val)
  }
}
