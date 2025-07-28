use uuid::Uuid;

/// A reference to an image stored in the database.
#[qubit::ts]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Deserialize, serde::Serialize)]
pub struct ImageRef {
  pub id: Uuid,
  pub temp: bool,
}

impl ImageRef {
  pub fn temp(id: Uuid) -> Self {
    Self { id, temp: true }
  }

  pub(super) fn key(&self) -> String {
    if self.temp {
      format!("temp:{}", self.id)
    } else {
      format!("image:{}", self.id)
    }
  }
}
