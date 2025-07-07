#[derive(Clone, Debug, serde::Deserialize, serde::Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub struct NozzlePos {
  pub target: i16,
  pub actual: i16,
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

impl NozzleStatusMsg {
  pub fn get_nozzle(&self, id: u8) -> &NozzlePos {
    match id {
      1 => &self.nozzle1,
      2 => &self.nozzle2,
      3 => &self.nozzle3,
      4 => &self.nozzle4,
      5 => &self.nozzle5,
      6 => &self.nozzle6,
      7 => &self.nozzle7,
      8 => &self.nozzle8,
      i => panic!("Nozzle {i} does not exist"),
    }
  }
}

impl From<NozzleStatusMsg> for super::AnyMessage {
  fn from(val: NozzleStatusMsg) -> Self {
    super::AnyMessage::NozzleStatus(val)
  }
}
