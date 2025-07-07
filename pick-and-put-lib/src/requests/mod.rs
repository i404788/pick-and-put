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

use crate::maybe_tag::MaybeTag;

#[derive(Debug, serde::Deserialize, serde::Serialize)]
pub enum Request {
  Feeder(Feeder),
  Nozzle(Nozzle),
  NozzleTo(NozzleTo),
  MoveTo(MoveTo),
  Position(Position),

  Conveyor(Conveyor),
  ConveyorMove(ConveyorMove),
  ConveyorTrackSize(ConveyorTrackSize),

  CameraCapture(CameraCapture),
  CameraCaptureNozzles(CameraCaptureNozzles),

  PickUpFeeder(PickUpFeeder),
  PickUpPosition(PickUpPosition),

  PlaceDown(PlaceDown),
}

impl From<Request> for MaybeTag<Request> {
  fn from(val: Request) -> Self {
    MaybeTag::untagged(val)
  }
}
