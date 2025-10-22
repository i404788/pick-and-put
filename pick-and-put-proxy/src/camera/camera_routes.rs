use std::collections::BTreeMap;

use image::GrayImage;
use qubit::handler;

use crate::database::ImageEntry;
use crate::head::{HeadMoveTo, get_moveman, move_wait, nearest_camera_head};
use crate::{RouteCtx, make_router, px_to_mm};

use crate::camera::{CameraSide, CaptureArgs, mm_to_px};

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
    let (align, camera) = nearest_camera_head(current_x, current_y, position.x, position.y);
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
  xy1: (f32, f32),
  xy2: (f32, f32),
  args: CaptureArgs,
) -> crate::Result<ImageEntry> {
  let (x1, y1) = xy1;
  let (x2, y2) = xy2;

  let (x1, x2) = if x1 < x2 { (x1, x2) } else { (x2, x1) };
  let (y1, y2) = if y1 < y2 { (y1, y2) } else { (y2, y1) };

  let image_mm = px_to_mm(300f32, CameraSide::Left);

  let x_dist = x2 - x1;
  let y_dist = y2 - y1;
  let x_images_count = (x_dist / image_mm).ceil() as usize;
  let y_images_count = (y_dist / image_mm).ceil() as usize;

  let mut root: GrayImage =
    GrayImage::new(x_images_count as u32 * 300, y_images_count as u32 * 300);

  for x_i in 0..x_images_count {
    let x = x1 + (image_mm / 2f32) + (x_i as f32 * image_mm);
    let x_image = x_i as i64 * 300;
    let reversed = x_i % 2 == 1;

    for mut y_i in 0..y_images_count {
      if reversed {
        y_i = y_images_count - y_i - 1;
      }

      let y = y1 + (image_mm / 2f32) + (y_i as f32 * image_mm);
      let y_image = root.height() as i64 - (y_i + 1) as i64 * 300;

      let image = __capture_xy(HeadMoveTo::new_center(x, y), args).await?;
      image::imageops::replace(&mut root, &image, x_image, y_image);
    }
  }

  let mut root = image::imageops::crop(
    &mut root,
    0,
    0,
    mm_to_px(x_dist, CameraSide::Left) as u32,
    mm_to_px(y_dist, CameraSide::Left) as u32,
  )
  .to_image();

  let nwidth = root.width() / 3;
  let nheight = root.height() / 3;

  image::imageops::resize(
    &mut root,
    nwidth,
    nheight,
    image::imageops::FilterType::CatmullRom,
  );

  Ok(root.into())
}

make_router!(
  //
  capture,
  capture_xy,
  capture_nozzle,
  capture_all_nozzles,
  capture_big,
);
