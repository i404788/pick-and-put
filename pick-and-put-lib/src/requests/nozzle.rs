#[derive(Debug, serde::Serialize, serde::Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub enum Nozzle {
  Suck { id: u8 },
  SuckStop { id: u8 },
  Rotate { id: u8, degrees: f32 },

  Blow { id: u8 },
  Position { id: u8, pos: u64 },
  Down { id: u8 },
  Up { id: u8 },

  Status,
}

impl Nozzle {
  pub fn rotate(id: u8, degrees: f32) -> Self {
    Self::Rotate { id, degrees }
  }

  pub fn suck(id: u8) -> Self {
    Self::Suck { id }
  }

  pub fn suck_stop(id: u8) -> Self {
    Self::SuckStop { id }
  }

  pub fn blow(id: u8) -> Self {
    Self::Blow { id }
  }

  pub fn down(id: u8) -> Self {
    Self::Down { id }
  }

  pub fn up(id: u8) -> Self {
    Self::Up { id }
  }
}

impl From<Nozzle> for super::Request {
  fn from(val: Nozzle) -> Self {
    Self::Nozzle(val)
  }
}
