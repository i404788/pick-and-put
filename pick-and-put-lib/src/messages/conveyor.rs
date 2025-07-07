#[derive(Clone, Debug, serde::Deserialize, serde::Serialize)]
pub struct ConveryStatusMsg {
  // pcb_inside: bool,
  pub track_1_active: bool,
  pub track_2_active: bool,
  pub track_3_active: bool,

  pub width_initialized: bool,
  pub width_active: bool,
  pub width_zero: bool,
}

impl From<ConveryStatusMsg> for super::AnyMessage {
  fn from(val: ConveryStatusMsg) -> Self {
    super::AnyMessage::ConveyorStatus(val)
  }
}
