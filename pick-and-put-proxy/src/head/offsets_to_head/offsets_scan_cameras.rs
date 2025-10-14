use std::sync::LazyLock;

use image::{GrayImage, Luma};
use imageproc::point::Point;
use pick_and_put_lib::computer_vision::{find_fiducial_inverted, find_image};

use crate::head::convert_to_center_mm;

use super::OffsetsToHead;
use crate::camera::CameraSide;

static CAMCAP_FIDUCIAL: LazyLock<GrayImage> = LazyLock::new(|| {
  let bytes = include_bytes!("./camcap-fiducial.png");
  let image = image::load_from_memory(bytes).unwrap();
  image.into()
});

pub async fn offsets_scan_cameras() -> crate::Result<()> {
  let mut current = OffsetsToHead::load();

  let left = offsets_scan_camera(-OffsetsToHead::DEFAULT_CAMERA_X, CameraSide::Right).await?;
  current.set_camera_left(left.x, left.y);

  let right = offsets_scan_camera(OffsetsToHead::DEFAULT_CAMERA_X, CameraSide::Left).await?;
  current.set_camera_right(right.x, right.y);

  current.save();
  log::info!("Offset camera saved:\n{current:#?}");

  Ok(())
}

async fn offsets_scan_camera(offset_x: f32, side: CameraSide) -> crate::Result<Point<f32>> {
  use crate::camera::{CaptureArgs, capture};
  use crate::head::{HeadMoveTo, move_wait as move_head};

  let mut cargs = CaptureArgs::flash();
  cargs.brightness_prec = Some(0.2);
  cargs.flash_inner = Some(false);
  cargs.flash_outer = Some(false);
  cargs.flash_middle = Some(true);

  let mut tries = 10;
  let (cam_x, cam_y) = crate::position::Position::CameraBack.get_xy()?;
  let mut offset_x = offset_x;
  let mut offset_y = 0.0f32;
  loop {
    tries -= 1;

    move_head(HeadMoveTo::new(
      cam_x + offset_x,
      cam_y + offset_y,
      crate::head::Align::Center,
    ))
    .await?;

    let image = capture(side, &cargs).await?;

    let Some(scan) = find_fiducial_inverted(image.clone()) else {
      image.save(format!("./camera_{tries}.png")).unwrap();
      return Err(crate::PnpError::UnexpectedError(format!(
        "Could not find camera fiducial. Skipping"
      )));
    };

    imageproc::drawing::draw_filled_circle(&image, (scan.x as i32, scan.y as i32), 4, Luma([0]))
      .save(format!("./camera_{tries}.png"))
      .unwrap();

    let image_width = image.width() as f32; // To make it a center point.
    let scan = convert_to_center_mm(scan, image_width, side);

    log::info!("Scanned offset of {scan:?}");

    if scan.x.abs() <= 0.1 && scan.y.abs() <= 0.1 {
      return Ok(Point::new(offset_x, offset_y));
    }

    offset_x += scan.x;
    offset_y -= scan.y;

    if tries == 0 {
      log::warn!(
        "Second scan out of bounds camera x: {}, y: {}. Skipping",
        scan.x,
        scan.y
      );

      return Err(crate::PnpError::OffsetScanFailedSecondScan {
        scan: "camera",
        x: scan.x,
        y: scan.y,
      });
    }
  }
}
