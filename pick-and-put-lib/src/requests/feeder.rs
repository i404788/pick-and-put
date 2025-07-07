use crate::impl_from_request;

#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub enum Feeder {
  Open { id: u32 },
  Close { id: u32 },
}

impl Feeder {
  pub fn open(id: u32) -> Self {
    Feeder::Open { id }
  }

  pub fn close(id: u32) -> Self {
    Feeder::Close { id }
  }

  pub fn get_id(&self) -> u32 {
    match self {
      Feeder::Open { id } | Feeder::Close { id } => *id,
    }
  }
}

impl_from_request!(Feeder);
