use crate::RouteCtx;

use super::*;

#[qubit_macros::handler(mutation)]
pub async fn feeder_action(_ctx: RouteCtx, id: u8, action: FeederAction) -> crate::Result<()> {
  super::feeder_action(id, action).await
}
