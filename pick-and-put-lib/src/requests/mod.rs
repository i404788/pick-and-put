#[cfg(feature = "wasm")]
use wasm_bindgen::prelude::*;

mod pickup;
pub use pickup::*;

mod placedown;
pub use placedown::*;

mod nozzle;
pub use nozzle::*;

mod move_to;
pub use move_to::*;

mod position;
pub use position::*;

mod feeder;
pub use feeder::*;

mod conveyor;
pub use conveyor::*;

mod camera;
pub use camera::*;

mod program;
pub use program::*;

use crate::{create_enum_from, impl_serialize};

create_enum_from!(
  struct Request;
  enum ReqInner;

  ActiveProgramSet,
  ActiveProgramGetSteps,
  ActiveProgramGetStatus,
  ActiveProgramStart,
  ActiveProgramPause,
  ActiveProgramToStep,
  ActiveProgramStepOnce,

  FeederAction,

  NozzleAction,
  NozzleMoveTo,
  NozzleRotate,
  NozzleGetStatus,

  HeadMoveTo,
  HeadGetPosition,

  ConveyorAction,
  ConveyorMove,
  ConveyorSetTrackSize,

  CameraCapture,
  CameraCaptureNozzle,
  CameraCaptureFeeder,
  CameraCaptureAllNozzles,
  CameraCaptureAllFeederQr,

  PickUpFromFeeder,
  PickUpFromPosition,

  PlaceDownAtPosition
);

impl_serialize!(
  ActiveProgramSet,
  ActiveProgramGetSteps,
  ActiveProgramGetStatus,
  ActiveProgramStart,
  ActiveProgramPause,
  ActiveProgramToStep,
  ActiveProgramStepOnce,
  FeederAction,
  NozzleAction,
  NozzleMoveTo,
  NozzleRotate,
  NozzleGetStatus,
  HeadMoveTo,
  HeadGetPosition,
  ConveyorAction,
  ConveyorMove,
  ConveyorSetTrackSize,
  CameraCapture,
  CameraCaptureNozzle,
  CameraCaptureFeeder,
  CameraCaptureAllNozzles,
  CameraCaptureAllFeederQr,
  PickUpFromFeeder,
  PickUpFromPosition,
  PlaceDownAtPosition
);
