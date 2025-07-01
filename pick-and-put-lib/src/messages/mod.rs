mod camera;
pub use camera::*;

mod movement;
pub use movement::*;

mod conveyor;
pub use conveyor::*;

mod nozzle;
pub use nozzle::*;

use crate::PnpError;

#[derive(Debug, serde::Deserialize, serde::Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub enum AnyMessage {
  Position(PositionMsg),
  CapturedImage(CapturedImage),
  NozzleStatus(NozzleStatusMsg),
  ConveyorStatus(ConveryStatusMsg),
  Error(PnpError),
}

impl AnyMessage {
  pub fn is_error(&self) -> bool {
    matches!(self, AnyMessage::Error(_))
  }
}
