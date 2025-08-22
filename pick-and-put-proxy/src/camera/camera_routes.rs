use std::collections::BTreeMap;

use qubit::handler;

use crate::database::ImageEntry;
use crate::{RouteCtx, make_router};

use crate::camera::{CameraSide, CaptureArgs};

#[handler(query)]
async fn capture(_ctx: RouteCtx, side: CameraSide, args: CaptureArgs) -> crate::Result<ImageEntry> {
  Ok(super::capture(side, &args).await?.into())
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
  capture_nozzle,
  capture_all_nozzles,
);
