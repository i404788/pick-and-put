#[derive(Clone, Debug, serde::Deserialize, serde::Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub enum PickUp {
  Feeder {
    nozzle_id: u8,
    feeder_id: u8,
    rotation: f32,
  },
  Position {
    nozzle_id: u8,
    rotation: f32,
    x: f32,
    y: f32,
  },
}

impl From<PickUp> for super::Request {
  fn from(val: PickUp) -> Self {
    Self::PickUp(val)
  }
}

#[derive(Clone, Debug, serde::Deserialize, serde::Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub struct PlaceDown {
  pub nozzle_id: u8,
  pub x: u16,
  pub y: u16,
}

impl From<PlaceDown> for super::Request {
  fn from(val: PlaceDown) -> Self {
    Self::PlaceDown(val)
  }
}
