use std::collections::BTreeMap;

#[derive(Debug, Clone, serde::Deserialize, serde::Serialize)]
#[qubit::ts]
pub struct NozzlePos {
  pub target: i16,
  pub actual: i16,
}

#[derive(Debug, Clone, serde::Deserialize, serde::Serialize)]
#[qubit::ts]
pub struct NozzleStatus {
  nozzles: BTreeMap<u8, NozzlePos>,
}

impl NozzleStatus {
  pub fn new(nozzles: BTreeMap<u8, NozzlePos>) -> Self {
    Self { nozzles }
  }

  pub fn get_nozzle(&self, id: u8) -> NozzlePos {
    self.nozzles.get(&id).expect("Invalid nozzle id").clone()
  }

  pub fn all_nozzles(&self) -> Vec<NozzlePos> {
    self.nozzles.clone().into_values().collect()
  }
}
