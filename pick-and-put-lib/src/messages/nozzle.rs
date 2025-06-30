#[derive(Clone, Debug, serde::Deserialize, serde::Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub struct NozzlePos {
  pub target: u16,
  pub actual: u16,
}

#[derive(Clone, Debug, serde::Deserialize, serde::Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub struct NozzleStatusMsg {
  pub nozzle1: NozzlePos,
  pub nozzle2: NozzlePos,
  pub nozzle3: NozzlePos,
  pub nozzle4: NozzlePos,
  pub nozzle5: NozzlePos,
  pub nozzle6: NozzlePos,
  pub nozzle7: NozzlePos,
  pub nozzle8: NozzlePos,
}

impl From<NozzleStatusMsg> for super::AnyMessage {
  fn from(val: NozzleStatusMsg) -> Self {
    super::AnyMessage::NozzleStatus(val)
  }
}
