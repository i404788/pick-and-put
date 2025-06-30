#[derive(thiserror::Error, Debug)]
pub enum PNPPError {
  #[error("Sending: {0}")]
  Send(String),

  #[error("Recv: {0}")]
  Recv(String),

  #[error("Tungstenite: {0}")]
  Tungstenite(String),

  #[error("Websocket serialization: {0}")]
  WsSerialize(String),

  #[error("Websocket deserialization: {0}")]
  WsDeserialize(String),

  #[error("Unexpected: {0}")]
  UnexpectedError(String),
}
