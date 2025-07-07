#[derive(Debug, serde::Deserialize, serde::Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub struct CapturedImage {
  pub width: u32,
  pub height: u32,
  pub png: Vec<u8>,
  pub nozzle_id: Option<u8>,
}

impl From<CapturedImage> for super::AnyMessage {
  fn from(val: CapturedImage) -> Self {
    super::AnyMessage::CapturedImage(val)
  }
}
