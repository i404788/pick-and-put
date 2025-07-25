use futures::Stream;
use qubit_macros::handler;

use crate::RouteCtx;

use super::*;

#[handler(mutation)]
pub async fn head_move_to_wait(
  _ctx: RouteCtx,
  x: f32,
  y: f32,
  align: Align,
  speed: Option<f32>,
  acceleration: Option<f32>,
) -> crate::Result<()> {
  let mut move_to = MoveTo::new(x, y, align);
  if let Some(speed) = speed {
    move_to = move_to.with_speed(speed);
  }
  if let Some(acceleration) = acceleration {
    move_to = move_to.with_accel(acceleration);
  }

  move_and_wait(move_to).await
}

#[handler(subscription)]
pub async fn head_subscribe_position(_ctx: RouteCtx) -> impl Stream<Item = HeadPosition> {
  POSITION.subscribe().await
}

#[handler(query)]
pub async fn head_get_position(_ctx: RouteCtx) -> crate::Result<HeadPosition> {
  let pos = get_position().await?;
  Ok(pos)
}
