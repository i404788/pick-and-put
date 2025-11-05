mod pickup;
mod placedown;

struct NozzlePosition {
  x: f32,
  y: f32,
  z: f32,
  rotation: f32,
}

impl Default for NozzlePosition {
  fn default() -> Self {
    Self {
      x: 0.0,
      y: 0.0,
      z: 15.0, // Default Z position
      rotation: 0.0,
    }
  }
}

pub use pickup::*;
pub use placedown::*;

pub mod routes {

  use super::pickup::PickUpFrom;
  use super::placedown::PlacedownTo;
  use crate::RouteCtx as Ctx;
  use crate::active_run::StepCache;

  #[qubit::handler(mutation)]
  pub async fn pickup(_ctx: Ctx, nozzle_id: u8, from: PickUpFrom) -> crate::Result<()> {
    use crate::pickplace::pickup::Pickup;
    let cache = StepCache::default();
    super::pickup::pickup(
      &Pickup {
        speed_prec: None,
        nozzle_id,
        from,
      },
      &cache,
      None,
      None,
    )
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
