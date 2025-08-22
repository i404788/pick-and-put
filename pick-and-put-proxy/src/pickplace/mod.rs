mod pickup;
mod placedown;

struct NozzlePosition {
  x: f32,
  y: f32,
  z: i16,
  rotation: f32,
}

impl Default for NozzlePosition {
  fn default() -> Self {
    Self {
      x: 0.0,
      y: 0.0,
      z: 150, // Default Z position
      rotation: 0.0,
    }
  }
}

impl NozzlePosition {
  pub fn new(x: f32, y: f32, z: i16) -> Self {
    Self {
      x,
      y,
      z,
      rotation: 0.0,
    }
  }

  pub fn with_rotation(mut self, rotation: f32) -> Self {
    self.rotation = rotation;
    self
  }

  pub fn with_params(self, params: PickupParams) -> Self {
    Self {
      x: self.x + params.offset_x.unwrap_or(0.0),
      y: self.y + params.offset_y.unwrap_or(0.0),
      z: self.z + params.offset_z.unwrap_or(0),
      rotation: self.rotation + params.angle.unwrap_or(0.0),
    }
  }
}

pub use pickup::*;
pub use placedown::*;

use crate::database::PickupParams;

pub mod routes {
  use super::pickup::PickUpFrom;
  use super::placedown::PlacedownTo;
  use crate::RouteCtx as Ctx;

  #[qubit::handler(mutation)]
  pub async fn pickup(_ctx: Ctx, nozzle_id: u8, from: PickUpFrom) -> crate::Result<()> {
    use crate::pickplace::pickup::Pickup;
    super::pickup::pickup(&Pickup {
      speed_prec: None,
      nozzle_id,
      from,
    })
    .await
  }

  #[qubit::handler(mutation)]
  pub async fn placedown(_ctx: Ctx, nozzle_id: u8, to: PlacedownTo) -> crate::Result<()> {
    use crate::pickplace::placedown::PlaceDown;
    super::placedown::placedown(&PlaceDown {
      nozzle_id,
      to,
      speed_prec: None,
    })
    .await
  }
}
