use std::array::TryFromSliceError;

use ulid::Ulid;

pub type Result<T> = std::result::Result<T, PnpError>;

#[qubit::ts]
#[derive(thiserror::Error, Clone, Debug, serde::Deserialize, serde::Serialize)]
#[serde(tag = "kind", content = "message")]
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

  #[error("Png conversion: {0}")]
  ImageConversion(String),
  #[error("Opening image {path}: {message}")]
  ImageOpen { path: String, message: String },

  #[error("Image missing used in")]
  ImageRefMissingUsed,

  #[error("Database: {0}")]
  Database(String),

  #[error("Database key `{key}` not found")]
  KeyNotFound {
    key: String,
    partition: &'static str,
  },

  #[error("Timeout: {0}")]
  Timeout(String),

  #[error("Missing component {component_id} in program {program_id}")]
  MissingComponent {
    component_id: String,
    program_id: String,
  },

  #[error("Missing nozzle or feeder not reachable (required: {allowed:?} for {value:?})")]
  MissingNozzle {
    allowed: Option<Vec<String>>,
    value: Option<String>,
  },

  #[error("No fiducial detected at ({x}, {y})")]
  FailedFiducialDetection { x: f32, y: f32 },

  #[error("Missing any nozzle for component {component_id} in program {program_id}")]
  NoAllowedNozzlesForComponent {
    component_id: String,
    program_id: String,
  },

  #[error("While scanning {scan} offset, second scan out of bounds x: {x}, y: {y}")]
  OffsetScanFailedSecondScan { scan: &'static str, x: f32, y: f32 },

  #[error("No active run compiled")]
  NoActiveRun,

  #[error("No active run compiled")]
  TrayEmpty {
    #[ts(as = "String")]
    tray_id: Ulid,
  },

  #[error("Bad request: {0}")]
  BadRequest(String),

  #[error("Unreachable reached")]
  Unreachable,

  #[error("No active program set")]
  ActiveRunNotSet,

  #[error("Database error: {0}")]
  FeoxDb(String),

  #[error("Ulid decode error: {0}")]
  UlidError(String),
}

impl From<protocol::PnpCommunicationError> for PnpError {
  fn from(err: protocol::PnpCommunicationError) -> Self {
    PnpError::MachineError(err.to_string())
  }
}

impl From<ulid::DecodeError> for PnpError {
  fn from(err: ulid::DecodeError) -> Self {
    PnpError::UlidError(err.to_string())
  }
}

impl From<feox_db::FeoxDbError> for PnpError {
  fn from(err: feox_db::FeoxDbError) -> Self {
    PnpError::FeoxDb(err.to_string())
  }
}

impl From<TryFromSliceError> for PnpError {
  fn from(err: TryFromSliceError) -> Self {
    PnpError::Deserialize(err.to_string())
  }
}

impl From<fjall::Error> for PnpError {
  fn from(err: fjall::Error) -> Self {
    PnpError::Database(err.to_string())
  }
}
