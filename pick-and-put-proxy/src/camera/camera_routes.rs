use std::collections::BTreeMap;

use qubit_macros::handler;

use crate::{RouteCtx, make_router};

use crate::camera::{CameraSide, CaptureArgs};
use crate::images::{ImageData, ImageRef, image_save};
use crate::px_to_mm;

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

  {
    use crate::nozzle::{NozzleMemory, NozzleMemoryState, NozzleRotate, rotate};
    use imageproc::image::GrayImage;
    use pick_and_put_lib::computer_vision::find_bounding_rect;

    let img_width = image.width as f32;
    let img_height = image.height as f32;

    let gray_image = GrayImage::try_from(image).unwrap();
    if let Some(rect) = find_bounding_rect(&gray_image.into()) {
      let angle = rect.rotation();
      let center_comp = rect.center();
      let offset_x = px_to_mm(center_comp.x - img_width / 2.0, side);
      let offset_y = px_to_mm(center_comp.y - img_height / 2.0, side);

      rotate(&NozzleRotate {
        id: nozzle_id,
        degrees: -angle,
        ..Default::default()
      })
      .await
      .unwrap();

      dbg!(offset_x, offset_y, angle,);

      NozzleMemory::get_mut(nozzle_id).await.state = NozzleMemoryState::Component {
        offset_x,
        offset_y,
        angle,
      };
    } else {
      // TODO: Maybe nozzle is not sucking?
      NozzleMemory::get_mut(nozzle_id).await.state = NozzleMemoryState::SuckingEmpty;
      log::warn!("No component found for nozzle {nozzle_id} on {side:?}");
    }
  }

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
