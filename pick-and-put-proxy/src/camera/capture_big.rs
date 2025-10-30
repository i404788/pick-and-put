use futures::future::try_join;
use image::GrayImage;
use protocol::neoden_k1830::move_xy::MoveMan;
use tokio::spawn;

use crate::{
  CameraSide,
  camera::{CaptureArgs, capture, mm_to_px},
  head::{Align, HeadMoveTo, get_aligned_xy, get_moveman, move_ignore, move_wait},
  px_to_mm,
};

pub async fn capture_big(
  x: f32,
  y: f32,
  width: f32,
  height: f32,
  mut args: CaptureArgs,
) -> crate::Result<GrayImage> {
  // We will clip the images to this size so we can have fast data transfer
  let image_px = CameraSide::Left.image_max_size();
  let image_mm = px_to_mm(CameraSide::Left.image_max_size(), CameraSide::Left);

  // if args.force_size.is_some() {
  //   log::warn!("Capture args `size` will be overwritten with {image_px}");
  // }
  // args.force_size = Some(image_px);

  let x_images_count = (width / image_mm).ceil() as usize;
  let y_images_count = (height / image_mm).ceil() as usize;

  let mut root: GrayImage = GrayImage::new(
    x_images_count as u32 * image_px as u32,
    y_images_count as u32 * image_px as u32,
  );

  let moveman = get_moveman().await;

  for y_row in 0..y_images_count {
    // I don't know why image_mm / 2f32 is need but it fixes the offset
    // Also don't ask me why 2.75f32 because... It`s just there...
    let y = y - (image_mm / 2f32) - (y_row as f32 * image_mm);

    // Key is the x axis coordinate
    let mut captured: Vec<(f32, GrayImage)> = Vec::new();

    let x_start = x + (image_mm / 2f32);
    let x_end = x_start + (x_images_count as f32 * image_mm);

    // We need to convert the requested x to where the camleft is
    // So we can later use that value & returned value from the head
    // And plot them on the image itself.
    // If we didn't, we'd have images aligned to the left cam but not aligned on the root image.
    let (x_start_aligned, y_start_aligned) = get_aligned_xy(x_start, y, &Align::CamLeft)?;
    move_wait(HeadMoveTo {
      x: x_start_aligned,
      y: y_start_aligned,
      align: Align::Center,
      speed: Some(HeadMoveTo::BASE_SPEED * 3f32),
      acceleration: Some(HeadMoveTo::BASE_ACCEL * 3f32),
    })
    .await?;

    captured.push(capture_along_x_axis(moveman, &args).await?);

    let (x_end_aligned, y_end_aligned) = get_aligned_xy(x_end, y, &Align::CamLeft)?;
    move_ignore(HeadMoveTo {
      x: x_end_aligned,
      y: y_end_aligned,
      align: Align::Center,
      speed: Some(85f32),
      acceleration: Some(HeadMoveTo::BASE_ACCEL * 3f32),
    })
    .await?;

    loop {
      captured.push(capture_along_x_axis(moveman, &args).await?);

      let status = moveman.status().await?;
      if status.is_idle()? {
        break;
      }
    }

    for (x, image) in captured.iter() {
      let x = *x - x_start_aligned;
      let x = mm_to_px(x, CameraSide::Left);

      let y = y_row as i64 * image_px as i64;
      image::imageops::overlay(&mut root, image, x as i64, y);
    }
  }

  let root = image::imageops::crop(
    &mut root,
    0,
    0,
    mm_to_px(width, CameraSide::Left) as u32,
    mm_to_px(height, CameraSide::Left) as u32,
  )
  .to_image();

  Ok(root)
}

async fn capture_along_x_axis(
  moveman: &MoveMan,
  cargs: &CaptureArgs,
) -> crate::Result<(f32, GrayImage)> {
  use protocol::neoden_k1830::move_xy::NeodenMoveResp::HeadPosition;

  let (current_x, image) = try_join(
    async {
      let resp = moveman.status().await?;
      let HeadPosition { current_x, .. } = resp else {
        unreachable!();
      };

      spawn(crate::head::push_position(resp));
      Ok(current_x + 0.95f32)
    },
    capture(CameraSide::Left, cargs),
  )
  .await?;

  Ok((current_x, image))
}
