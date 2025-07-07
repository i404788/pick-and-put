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
