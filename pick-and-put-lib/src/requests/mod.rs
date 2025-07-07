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

use crate::create_enum_from;

create_enum_from!(
  enum Request;

  FeederAction,

  NozzleAction,
  NozzleMoveTo,
  NozzleGetStatus,

  HeadMoveTo,
  HeadGetPosition,

  ConveyorAction,
  ConveyorMove,
  ConveyorSetTrackSize,

  CameraCapture,
  CameraCaptureAllNozzles,

  PickUpFromFeeder,
  PickUpFromPosition,

  PlaceDownAtPosition
);
