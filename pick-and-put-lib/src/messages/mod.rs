mod captured_image;

#[cfg(feature = "wasm")]
use wasm_bindgen::prelude::*;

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
  CapturedNozzles,
  Errored
);

#[cfg_attr(feature = "wasm", wasm_bindgen)]
impl Message {
  #[cfg_attr(feature = "wasm", wasm_bindgen)]
  pub fn into_image(self) -> CapturedImage {
    match self {
      Self::CapturedImage(img) => img,
      _ => panic!("Not an img"),
    }
  }
}
