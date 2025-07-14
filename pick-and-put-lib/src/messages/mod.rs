#[cfg(feature = "wasm")]
use wasm_bindgen::prelude::*;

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
  struct Message;
  enum MsgInner;

  HeadPosition,
  NozzleStatus,
  ConveyorStatus,

  ActiveProgramSteps,
  ActiveProgramStatus,
  ActiveProgramErrored,

  CapturedImage,
  CapturedNozzles,
  Errored
);
