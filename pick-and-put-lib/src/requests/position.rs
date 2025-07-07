use crate::impl_from_request;

#[derive(Clone, Debug, serde::Deserialize, serde::Serialize)]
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

impl_from_request!(Position);
