use qubit_macros::handler;

use crate::RouteCtx;

#[handler(mutation)]
pub async fn nozzle_move_to(
  _ctx: RouteCtx,
  nozzle_id: u8,
  position: i16,
  speed: Option<u8>,
) -> crate::Result<()> {
  let mut move_to = super::MoveTo::to(nozzle_id, position);
  if let Some(speed) = speed {
    move_to = move_to.with_speed(speed);
  }

  super::move_to_wait(&move_to).await?;

  Ok(())
}

#[handler(mutation)]
pub async fn nozzle_action(
  _ctx: RouteCtx,
  nozzle_id: u8,
  action: super::NozzleAction,
) -> crate::Result<()> {
  super::action(nozzle_id, &action).await?;
  Ok(())
}

#[handler(query)]
pub async fn nozzle_rotate(
  _ctx: RouteCtx,
  id: u8,
  degrees: f32,
  speed: Option<u32>,
  acceleration: Option<u32>,
) -> crate::Result<()> {
  let mut args = super::NozzleRotate::new(id, degrees);
  if let Some(speed) = speed {
    args.speed = speed;
  };
  if let Some(acceleration) = acceleration {
    args.acceleration = acceleration;
  }

  super::rotate(&args).await?;

  Ok(())
}
