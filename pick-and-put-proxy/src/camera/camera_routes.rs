use std::collections::BTreeMap;

use qubit_macros::handler;

use crate::{RouteCtx, make_router};

use crate::camera::{CameraSide, CaptureArgs};
use crate::images::{ImageData, ImageRef, image_save};

#[handler(query)]
async fn capture(_ctx: RouteCtx, side: CameraSide, args: CaptureArgs) -> crate::Result<ImageRef> {
  let image = super::capture(side, &args).await?;
  image_save(image.try_into()?)
}

#[handler(query)]
async fn captureNozzle(
  _ctx: RouteCtx,
  nozzle_id: u8,
  side: CameraSide,
  args: super::CaptureArgs,
) -> crate::Result<ImageRef> {
  let image = super::capture_nozzle(nozzle_id, side, args).await?;
  let image = ImageData::try_from(image)?;
  let image_ref = image_save(image.clone())?;

  Ok(image_ref)
}

#[handler(query)]
async fn captureAllNozzles(
  _ctx: RouteCtx,
  side: CameraSide,
  args: super::CaptureArgs,
) -> crate::Result<BTreeMap<u8, ImageRef>> {
  let map = super::capture_all_nozzles(side, args).await?;

  map
    .into_iter()
    .map(|(id, img)| Ok((id, image_save(img.try_into()?)?)))
    .collect::<crate::Result<BTreeMap<u8, ImageRef>>>()
}

make_router!(
  //
  capture,
  captureNozzle,
  captureAllNozzles,
);
