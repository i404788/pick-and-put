use crate::router::*;

#[derive(Debug, Clone, serde::Deserialize, serde::Serialize)]
#[qubit::ts(tag = "type")]
pub enum ProgramStep {
  HeadMoveTo(head::HeadMoveTo),
  PlaceDown(pickplace::PlaceDown),
  PickUp(pickplace::Pickup),
  AlignNozzles(pickplace::NozzlesAlign),
}
