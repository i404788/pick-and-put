use std::{collections::BTreeMap, iter::Map};

use image::GrayImage;
use protocol::neoden_k1830::move_xy::MoveMan;

use crate::{
  CameraSide,
  camera::{CaptureArgs, capture, mm_to_px},
  head::{
    Align::{self, CamRight},
    HeadMoveTo, get_aligned_xy, get_moveman, move_ignore, move_wait,
  },
  px_to_mm,
};

async fn capture_big(
  xy1: (f32, f32),
  xy2: (f32, f32),
  args: CaptureArgs,
) -> crate::Result<GrayImage> {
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

  let moveman = get_moveman().await;

  for y_i in 0..y_images_count {
    let y = y1 + (image_mm / 2f32) + (y_i as f32 * image_mm);
    let y_image = y_i as i64 * 300;

    // Key is the x axis coordinate
    let mut captured: Vec<(f32, GrayImage)> = Vec::new();

    let x_start = x1 + (image_mm / 2f32);
    let x_end = x_start + (x_images_count as f32 * image_mm);

    let (x_start_aligned, y_start_aligned) = get_aligned_xy(x_start, y, &CamRight)?;
    move_wait(HeadMoveTo {
      x: x_start_aligned,
      y: y_start_aligned,
      align: Align::Center,
      speed: Some(600f32),
      acceleration: None,
    })
    .await?;

    {
      let (x, image) = capture_along_x_axis(moveman, &args).await?;
      captured.push((x - x_start_aligned, image));
    }

    let (x_end_aligned, y_end_aligned) = get_aligned_xy(x_end, y, &CamRight)?;
    move_ignore(HeadMoveTo {
      x: x_end_aligned,
      y: y_end_aligned,
      align: Align::Center,
      speed: Some(100f32),
      acceleration: None,
    })
    .await?;

    loop {
      let (x, image) = capture_along_x_axis(moveman, &args).await?;
      captured.push((x - x_start_aligned, image));

      let status = moveman.status().await?;
      if status.is_idle()? {
        break;
      }
    }

    for (x, image) in captured.iter() {
      image::imageops::overlay(&mut root, image, *x as i64, y_image);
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

  Ok(root)
}

async fn capture_along_x_axis(
  moveman: &MoveMan,
  cargs: &CaptureArgs,
) -> crate::Result<(f32, GrayImage)> {
  use protocol::neoden_k1830::move_xy::NeodenMoveResp::HeadPosition;

  let HeadPosition { current_x, .. } = moveman.status().await? else {
    unreachable!();
  };

  let image = capture(CameraSide::Right, cargs).await?;
  Ok((current_x, image))
}
