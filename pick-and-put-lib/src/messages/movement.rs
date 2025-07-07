#[derive(Clone, Debug, serde::Deserialize, serde::Serialize)]
pub struct PositionMsg {
  pub current_x: f32,
  pub target_x: f32,
  pub current_y: f32,
  pub target_y: f32,
}

impl From<PositionMsg> for super::AnyMessage {
  fn from(val: PositionMsg) -> Self {
    super::AnyMessage::Position(val)
  }
}
