mod pickplace;
pub use pickplace::*;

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
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub enum Request {
  Feeder(Feeder),
  Nozzle(Nozzle),
  MoveTo(MoveTo),
  Position(Position),
  Conveyor(Conveyor),

  CameraCapture(CameraCapture),
  CameraCaptureNozzles(CameraCaptureNozzles),

  PickUp(PickUp),
  PlaceDown(PlaceDown),
}

impl From<Request> for MaybeTag<Request> {
  fn from(val: Request) -> Self {
    MaybeTag::untagged(val)
  }
}
