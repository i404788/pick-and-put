use image::Luma;
use imageproc::point::Point;
use pick_and_put_lib::computer_vision::find_fiducial;

use crate::head::convert_to_center_mm;

use super::OffsetsToHead;

pub async fn offsets_scan_cameras() -> crate::Result<()> {
  let mut current = OffsetsToHead::load();

  let left = offsets_scan_camera(-OffsetsToHead::DEFAULT_CAMERA_X, 0.0).await?;
  current.set_camera_left(left.x, left.y);

  let right = offsets_scan_camera(OffsetsToHead::DEFAULT_CAMERA_X, 0.0).await?;
  current.set_camera_right(right.x, right.y);

  current.save();
  log::info!("Offset camera saved:\n{current:#?}");

  Ok(())
}

async fn offsets_scan_camera(expected_x: f32, expected_y: f32) -> crate::Result<Point<f32>> {
  use crate::camera::{CameraSide, CaptureArgs, capture};
  use crate::head::{HeadMoveTo, move_wait as move_head};

  let mut cargs = CaptureArgs::flash();
  cargs.brightness_prec = Some(0.99);
  cargs.flash_inner = Some(false);

  let (cam_x, cam_y) = crate::position::Position::CameraFront.get_xy()?;

  move_head(HeadMoveTo::new(
    cam_x + expected_x,
    cam_y + expected_y, // Nozzle offset y
    crate::head::Align::Center,
  ))
  .await?;

  let image = capture(CameraSide::Front, &cargs).await?;

  if let Some(p) = find_fiducial(image.clone()) {
    let img = imageproc::drawing::draw_cross(&image, Luma([255]), p.x as i32, p.y as i32);
    img.save(format!("./camera_{expected_x}.png")).unwrap();
  }

  let image_width = image.width() as f32; // To make it a center point.
  let Some(center_point) =
    find_fiducial(image).map(|p| convert_to_center_mm(p, image_width, CameraSide::Front))
  else {
    return Err(crate::PnpError::UnexpectedError(format!(
      "Could not find camera fiducial. Skipping"
    )));
  };

  let offset_x = expected_x - center_point.x;
  let offset_y = expected_y + center_point.y;

  move_head(HeadMoveTo::new(
    cam_x + offset_x,
    cam_y + offset_y,
    crate::head::Align::Center,
  ))
  .await?;

  let image = capture(CameraSide::Front, &cargs).await?;

  let second_scan = find_fiducial(image)
    .map(|p| convert_to_center_mm(p, image_width, CameraSide::Front))
    .ok_or(crate::PnpError::UnexpectedError(format!(
      "Could not find camera fiducial. Skipping"
    )))?;

  if second_scan.x > 0.1 || second_scan.y.abs() > 0.1 {
    log::warn!(
      "Second scan out of bounds camera x: {}, y: {}. Skipping",
      second_scan.x,
      second_scan.y
    );

    return Err(crate::PnpError::OffsetScanFailedSecondScan {
      scan: "camera",
      x: second_scan.x,
      y: second_scan.y,
    });
  }

  Ok(second_scan)
}
