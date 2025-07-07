mod captured_image;
pub use captured_image::*;

mod head_position;
pub use head_position::*;

mod conveyor_status;
pub use conveyor_status::*;

mod nozzle_status;
pub use nozzle_status::*;

use crate::{PnpError, create_enum_from};

create_enum_from!(
  enum Message;
  HeadPosition,
  NozzleStatus,
  ConveyorStatus,

  CapturedImage,
  PnpError
);

impl Message {
  pub fn is_error(&self) -> bool {
    matches!(self, Message::PnpError(_))
  }
}
