#[derive(thiserror::Error, Debug, serde::Deserialize, serde::Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub enum PnpError {
  #[error("Sending: {0}")]
  Send(String),

  #[error("Recv: {0}")]
  Recv(String),

  #[error("Tungstenite: {0}")]
  Tungstenite(String),

  #[error("Deserialize: {0}")]
  Deserialize(String),

  #[error("Serialize: {0}")]
  Serialize(String),

  #[error("Machine: {0}")]
  MachineError(String),

  #[error("Unexpected: {0}")]
  UnexpectedError(String),

  #[error("Bad request: {0}")]
  BadRequest(String),
}

impl From<PnpError> for crate::messages::AnyMessage {
  fn from(val: PnpError) -> Self {
    Self::Error(val)
  }
}
