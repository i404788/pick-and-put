mod captured_image;
pub use captured_image::*;

mod head_position;
pub use head_position::*;

mod conveyor_status;
pub use conveyor_status::*;

mod nozzle_status;
pub use nozzle_status::*;

mod errored;
pub use errored::*;

mod program;
pub use program::*;

use crate::create_enum_from;

create_enum_from!(
  enum Message;
  HeadPosition,
  NozzleStatus,
  ConveyorStatus,

  ActiveProgramSteps,
  ActiveProgramStatus,
  ActiveProgramErrored,

  CapturedImage,
  Errored
);

impl Message {
  pub fn is_error(&self) -> bool {
    matches!(self, Message::Errored(_))
  }
}
