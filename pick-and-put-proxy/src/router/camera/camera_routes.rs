use std::collections::BTreeMap;

use qubit_macros::handler;

use crate::RouteCtx;

#[handler(query)]
pub async fn camera_capture(
  _ctx: RouteCtx,
  args: super::CaptureArgs,
) -> crate::Result<super::ImageWebp> {
  super::capture(&args).await?.try_into()
}

#[handler(query)]
pub async fn camera_capture_nozzle(
  _ctx: RouteCtx,
  nozzle_id: u8,
  args: super::CaptureArgs,
) -> crate::Result<super::ImageWebp> {
  super::capture_nozzle(nozzle_id, args).await?.try_into()
}

#[handler(query)]
pub async fn camera_capture_all_nozzles(
  _ctx: RouteCtx,
  args: super::CaptureArgs,
) -> crate::Result<BTreeMap<u8, super::ImageWebp>> {
  let map = super::capture_all_nozzles(args).await?;

  map
    .into_iter()
    .map(|(id, img)| Ok((id, img.try_into()?)))
    .collect::<crate::Result<BTreeMap<u8, super::ImageWebp>>>()
}
