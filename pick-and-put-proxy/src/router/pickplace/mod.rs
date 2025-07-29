mod align;
mod pickup;
mod placedown;

pub use align::*;
pub use pickup::*;
pub use placedown::*;

pub mod routes {
  use super::pickup::PickUpFrom;
  use super::placedown::PlacedownTo;
  use crate::RouteCtx as Ctx;

  #[qubit_macros::handler(mutation)]
  pub async fn pickup(_ctx: Ctx, nozzle_id: u8, from: PickUpFrom) -> crate::Result<()> {
    use crate::router::pickplace::pickup::Pickup;
    super::pickup::pickup(&Pickup { nozzle_id, from }).await
  }

  #[qubit_macros::handler(mutation)]
  pub async fn placedown(_ctx: Ctx, nozzle_id: u8, to: PlacedownTo) -> crate::Result<()> {
    use crate::router::pickplace::placedown::PlaceDown;
    super::placedown::placedown(&PlaceDown { nozzle_id, to }).await
  }
}
