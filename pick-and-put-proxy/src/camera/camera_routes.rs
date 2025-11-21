use std::collections::BTreeMap;

use image::GrayImage;
use qubit::handler;

use crate::database::ImageEntry;
use crate::head::{HeadMoveTo, get_moveman, move_wait, nearest_camera_head};
use crate::{RouteCtx, make_router};

use crate::camera::{CameraSide, CaptureArgs};

#[handler(query)]
async fn capture(_ctx: RouteCtx, side: CameraSide, args: CaptureArgs) -> crate::Result<ImageEntry> {
  Ok(super::capture(side, &args).await?.into())
}

#[handler(query, name = "captureXY")]
async fn capture_xy(
  _ctx: (),
  position: HeadMoveTo,
  args: CaptureArgs,
) -> crate::Result<ImageEntry> {
  Ok(__capture_xy(position, args).await?.into())
}

async fn __capture_xy(position: HeadMoveTo, args: CaptureArgs) -> crate::Result<GrayImage> {
  #[cfg(feature = "simulate")]
  return Ok(super::capture(CameraSide::Left, &args).await?.into());

  let moveman = get_moveman().await;

  if let protocol::neoden_k1830::move_xy::NeodenMoveResp::HeadPosition {
    current_x,
    current_y,
    ..
  } = moveman.status().await?
  {
    let (align, camera) =
      nearest_camera_head(current_x.into(), current_y.into(), position.x, position.y);
    move_wait(HeadMoveTo {
      x: position.x,
      y: position.y,
      align,
      speed: None,
      acceleration: None,
    })
    .await?;

    return super::capture(camera, &args).await;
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

#[handler(query, name = "captureBig")]
async fn capture_big(
  _ctx: (),
  x: f64,
  y: f64,
  width: f64,
  height: f64,
  args: CaptureArgs,
) -> crate::Result<ImageEntry> {
  Ok(
    super::capture_big::capture_big(x, y, width, height, args)
      .await?
      .into(),
  )
}

make_router!(
  //
  capture,
  capture_xy,
  capture_nozzle,
  capture_all_nozzles,
  capture_big,
);
