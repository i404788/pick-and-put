use std::collections::BTreeMap;

use qubit::handler;

use crate::database::ImageEntry;
use crate::head::{HeadMoveTo, HeadPosition, get_moveman, move_wait};
use crate::head::{get_aligned_xy, offsets::*};
use crate::{RouteCtx, make_router};

use crate::camera::{CameraSide, CaptureArgs};

#[handler(query)]
async fn capture(_ctx: RouteCtx, side: CameraSide, args: CaptureArgs) -> crate::Result<ImageEntry> {
  Ok(super::capture(side, &args).await?.into())
}

#[handler(query)]
async fn capture_xy(
  _ctx: RouteCtx,
  position: HeadMoveTo,
  args: CaptureArgs,
) -> crate::Result<ImageEntry> {
  let moveman = get_moveman().await;

  if let protocol::neoden_k1830::move_xy::NeodenMoveResp::HeadPosition {
    current_x,
    current_y,
    ..
  } = moveman.status().await?
  {
    let (align, camera) = closest_head_camera(current_x, current_y, position.x, position.y);
    let new_pos = get_aligned_xy(position.x, position.y, &align)?;
    move_wait(HeadMoveTo {
      x: new_pos.0,
      y: new_pos.1,
      align,
      speed: None,
      acceleration: None,
    })
    .await?;

    return Ok(super::capture(camera, &args).await?.into());
  }

  Err(crate::PnpError::Timeout(
    "Couldn't get position".to_string(),
  ))
}

#[handler(query, name = "captureNozzle")]
async fn capture_nozzle(
  _ctx: RouteCtx,
  nozzle_id: u8,
  side: CameraSide,
  args: super::CaptureArgs,
) -> crate::Result<ImageEntry> {
  Ok(
    super::capture_nozzle(nozzle_id, side, args, 1.0)
      .await?
      .into(),
  )
}

#[handler(query, name = "captureAllNozzles")]
async fn capture_all_nozzles(
  _ctx: RouteCtx,
  side: CameraSide,
  args: super::CaptureArgs,
) -> crate::Result<BTreeMap<u8, ImageEntry>> {
  let map = super::capture_all_nozzles(side, args).await?;

  map
    .into_iter()
    .map(|(id, img)| Ok((id, img.into())))
    .collect::<crate::Result<BTreeMap<u8, ImageEntry>>>()
}

make_router!(
  //
  capture,
  capture_xy,
  capture_nozzle,
  capture_all_nozzles,
);
