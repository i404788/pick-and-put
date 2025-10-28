use image::GrayImage;
use protocol::neoden_k1830::move_xy::MoveMan;

use crate::{
  CameraSide,
  camera::{CaptureArgs, capture, mm_to_px},
  head::{Align, HeadMoveTo, get_aligned_xy, get_moveman, move_ignore, move_wait},
  px_to_mm,
};

pub async fn capture_big(
  xy1: (f32, f32),
  xy2: (f32, f32),
  args: CaptureArgs,
) -> crate::Result<GrayImage> {
  let (x1, y1) = xy1;
  let (x2, y2) = xy2;

  let (x1, x2) = if x1 < x2 { (x1, x2) } else { (x2, x1) };
  let (y1, y2) = if y1 < y2 { (y1, y2) } else { (y2, y1) };

  let image_px = CameraSide::Left.image_size();
  let image_mm = px_to_mm(image_px, CameraSide::Left);

  let x_dist = x2 - x1;
  let y_dist = y2 - y1;
  let x_images_count = (x_dist / image_mm).ceil() as usize;
  let y_images_count = (y_dist / image_mm).ceil() as usize;

  let mut root: GrayImage = GrayImage::new(
    x_images_count as u32 * image_px as u32,
    y_images_count as u32 * image_px as u32,
  );

  let moveman = get_moveman().await;

  for y_row in 0..y_images_count {
    let y = y1 + (image_mm / 2f32) + (y_row as f32 * image_mm);

    // Key is the x axis coordinate
    let mut captured: Vec<(f32, GrayImage)> = Vec::new();

    let x_start = x1 + (image_mm / 2f32);
    let x_end = x_start + (x_images_count as f32 * image_mm);

    let y_start = y1 + (image_mm / 2f32);

    let (x_start_aligned, y_start_aligned) = get_aligned_xy(x_start, y_start, &Align::CamLeft)?;
    move_wait(HeadMoveTo {
      x: x_start_aligned,
      y: y_start_aligned,
      align: Align::Center,
      speed: Some(HeadMoveTo::BASE_SPEED * 3f32),
      acceleration: Some(HeadMoveTo::BASE_ACCEL * 3f32),
    })
    .await?;

    {
      let (x, image) = capture_along_x_axis(moveman, &args).await?;
      captured.push((x - x_start_aligned, image));
    }

    let (x_end_aligned, y_end_aligned) = get_aligned_xy(x_end, y_start, &Align::CamLeft)?;
    move_ignore(HeadMoveTo {
      x: x_end_aligned,
      y: y_end_aligned,
      align: Align::Center,
      speed: Some(80f32),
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
      let x = mm_to_px(*x, CameraSide::Left);
      let y_image = root.height() as i64 - (y_row + 1) as i64 * image_px as i64;
      println!("Image on {x} {y_image}");
      image::imageops::overlay(&mut root, image, x as i64, y_image);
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

  let nwidth = y_images_count as u32 * 120;
  let nheight = y_images_count as u32 * 120;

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

  let image = capture(CameraSide::Left, cargs).await?;
  Ok((current_x, image))
}
