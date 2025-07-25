use std::collections::BTreeMap;

use qubit_macros::handler;

use crate::RouteCtx;
use crate::router::camera::CaptureArgs;
use crate::router::images::ImageRef;

use crate::router::images::image_save;

#[handler(query)]
pub async fn camera_capture(_ctx: RouteCtx, args: CaptureArgs) -> crate::Result<ImageRef> {
  let image = super::capture(&args).await?;
  image_save(image.try_into()?)
}

#[handler(query)]
pub async fn camera_capture_nozzle(
  _ctx: RouteCtx,
  nozzle_id: u8,
  args: super::CaptureArgs,
) -> crate::Result<ImageRef> {
  let image = super::capture_nozzle(nozzle_id, args).await?;
  image_save(image.try_into()?)
}

#[handler(query)]
pub async fn camera_capture_all_nozzles(
  _ctx: RouteCtx,
  args: super::CaptureArgs,
) -> crate::Result<BTreeMap<u8, ImageRef>> {
  let map = super::capture_all_nozzles(args).await?;

  map
    .into_iter()
    .map(|(id, img)| Ok((id, image_save(img.try_into()?)?)))
    .collect::<crate::Result<BTreeMap<u8, ImageRef>>>()
}
