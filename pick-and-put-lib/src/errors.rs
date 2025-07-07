use std::array::TryFromSliceError;

#[derive(thiserror::Error, Clone, Debug, serde::Deserialize, serde::Serialize)]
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

  #[error("Unreachable reached")]
  Unreachable,
}

impl From<PnpError> for crate::messages::AnyMessage {
  fn from(val: PnpError) -> Self {
    Self::Error(val)
  }
}

impl From<TryFromSliceError> for PnpError {
  fn from(err: TryFromSliceError) -> Self {
    PnpError::Deserialize(err.to_string())
  }
}
