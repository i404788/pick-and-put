#[derive(Clone, Debug, serde::Deserialize, serde::Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub enum Position {
  Retreive,
  Initialize,
}

impl Position {
  pub fn get_position() -> Self {
    Self::Retreive
  }

  pub fn initialize() -> Self {
    Self::Initialize
  }
}

impl From<Position> for super::Request {
  fn from(val: Position) -> Self {
    Self::Position(val)
  }
}
