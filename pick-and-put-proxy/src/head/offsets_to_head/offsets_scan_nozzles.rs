use image::Luma;
use pick_and_put_lib::computer_vision::find_nozzle;

use crate::database::singletons::{OffsetsToHead, SingletonModel};

use crate::head::{NOZZLE_COUNT, convert_to_center_mm};

pub async fn offsets_scan_nozzles() -> crate::Result<()> {
  use crate::camera::{CameraSide, CaptureArgs, capture};
  use crate::head::{HeadMoveTo, move_wait as move_head};
  use crate::nozzle::move_wait as move_nozzle;

  let mut current = OffsetsToHead::load();
  let (cam_x, cam_y) = crate::position::Position::CameraFront.get_xy()?;

  let mut cargs = CaptureArgs::flash();
  cargs.brightness_prec = Some(0.99);
  cargs.flash_inner = Some(false);

  for nozzle_id in 1..=NOZZLE_COUNT {
    let expected_offset_x = OffsetsToHead::DEFAULT_NOZZLE_X * (nozzle_id as f64 - 4.5);
    let expected_offset_y = 0.45;

    move_head(HeadMoveTo::new(
      cam_x + expected_offset_x,
      cam_y + expected_offset_y, // Nozzle offset y
      crate::head::Align::Center,
    ))
    .await?;

    move_nozzle(nozzle_id as u8, 8.0, None, None).await?;

    let image = capture(CameraSide::Front, &cargs).await?;

    if let Some(p) = find_nozzle(image.clone()) {
      let img = imageproc::drawing::draw_cross(&image, Luma([255]), p.x as i32, p.y as i32);
      img.save(format!("./nozzle_{nozzle_id}.png")).unwrap();
    }

    let image_width = image.width() as f64; // To make it a center point.
    let Some(center_point) =
      find_nozzle(image).map(|p| convert_to_center_mm(p, image_width, CameraSide::Front))
    else {
      log::warn!("Could not find nozzle {nozzle_id}. Skipping");
      continue;
    };

    let offset_x = expected_offset_x - center_point.x;
    let offset_y = expected_offset_y + center_point.y;

    move_head(HeadMoveTo::new(
      cam_x + offset_x,
      cam_y + offset_y,
      crate::head::Align::Center,
    ))
    .await?;

    tokio::time::sleep(std::time::Duration::from_millis(50)).await;
    move_nozzle(nozzle_id as u8, 8.0, None, None).await?;
    let image = capture(CameraSide::Front, &cargs).await?;
    move_nozzle(nozzle_id as u8, 20.0, None, None).await?;

    let second_scan = find_nozzle(image)
      .map(|p| convert_to_center_mm(p, image_width, CameraSide::Front))
      .ok_or(crate::PnpError::UnexpectedError(format!(
        "Second scan failed {nozzle_id}. Skipping"
      )))?;

    if second_scan.x > 0.1 || second_scan.y.abs() > 0.1 {
      log::warn!(
        "Second scan out of bounds {nozzle_id} x: {}, y: {}. Skipping",
        second_scan.x,
        second_scan.y
      );
      continue;
    }

    current.set_nozzle(nozzle_id, offset_x, offset_y);
  }

  current.save();
  log::info!("Offset nozzles saved:\n{current:#?}");

  Ok(())
}
