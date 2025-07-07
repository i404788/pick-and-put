#[derive(Debug, serde::Serialize, serde::Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub enum Nozzle {
  Suck { id: u8 },
  SuckStop { id: u8 },
  Rotate { id: u8, degrees: f32 },
  Blow { id: u8 },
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
}

impl From<Nozzle> for super::Request {
  fn from(val: Nozzle) -> Self {
    Self::Nozzle(val)
  }
}

#[derive(Debug, serde::Serialize, serde::Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
pub struct NozzleTo {
  pub id: u8,
  pub position: i16,
  pub speed: u8,
}

impl From<NozzleTo> for super::Request {
  fn from(val: NozzleTo) -> Self {
    Self::NozzleTo(val)
  }
}

impl NozzleTo {
  pub fn down(id: u8) -> Self {
    Self {
      id,
      speed: 100,
      position: 6,
    }
  }

  pub fn up(id: u8) -> Self {
    Self {
      id,
      speed: 100,
      position: 2006,
    }
  }

  pub fn to(id: u8, position: i16) -> Self {
    Self {
      id,
      speed: 100,
      position,
    }
  }

  pub fn with_speed(mut self, speed: u8) -> Self {
    self.speed = speed;
    self
  }
}
