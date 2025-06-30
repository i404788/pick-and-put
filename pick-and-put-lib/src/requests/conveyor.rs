#[derive(Debug, serde::Deserialize, serde::Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub enum Conveyor {
  Move {
    track: u8,
    board_size: u16,
    board_steps: f32,
  },
  Raise,
  Lower,
  Block,
  Unblock,
  TrackZero,
  TrackSize {
    size: f32,
  },
}

impl From<Conveyor> for super::Request {
  fn from(val: Conveyor) -> Self {
    Self::Conveyor(val)
  }
}
