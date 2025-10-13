use image::Luma;
use imageproc::point::Point;
use pick_and_put_lib::computer_vision::find_nozzle;

use crate::head::NOZZLE_COUNT;

#[derive(Default, Debug, Clone, Copy, serde::Deserialize, serde::Serialize)]
pub struct OffsetToHead {
  /// The X offset oposed to the head center
  pub x: f32,
  /// The Y offset oposed to the head center
  pub y: f32,
}

#[derive(Default, Debug, Clone, Copy, serde::Deserialize, serde::Serialize)]
pub struct OffsetsToHead {
  pub nozzles: [OffsetToHead; super::NOZZLE_COUNT],
  pub camera_left: Option<OffsetToHead>,
  pub camera_right: Option<OffsetToHead>,
}

impl OffsetsToHead {
  const KEY: &str = "offset_nozzles";

  pub fn load() -> Self {
    let slice = crate::keyspace::get_singleton_partition()
      .get(Self::KEY)
      .expect("Could not get feeders attached");

    if let Some(bytes) = slice {
      crate::keyspace::deserialize(&bytes).expect("Could not deserialize feeders attached")
    } else {
      Self::default()
    }
  }

  pub fn set_nozzle(&mut self, id: usize, x: f32, y: f32) {
    self.nozzles[id - 1] = OffsetToHead { x, y };
  }

  pub fn set_camera_left(&mut self, x: f32, y: f32) {
    self.camera_left = Some(OffsetToHead { x, y });
  }

  pub fn set_camera_right(&mut self, x: f32, y: f32) {
    self.camera_right = Some(OffsetToHead { x, y });
  }

  pub fn save(&self) {
    let slice = crate::keyspace::serialize(self).expect("Could not serialize feeders attached");
    crate::keyspace::get_singleton_partition()
      .insert(Self::KEY, slice)
      .expect("Could not save feeders attached");
  }
}

/// The expected offset per nozzle
const EXPECTED_NOZZLE_OFFSET_X: f32 = -21.0;
const EXPECTED_CAMERA_OFFSET_X: f32 = 118.5;

fn convert_to_center_mm(src: Point<f32>, image_size: f32, side: crate::CameraSide) -> Point<f32> {
  let offset = image_size / 2.0;
  let src = Point::new(src.x - offset, src.y - offset);
  Point::new(crate::px_to_mm(src.x, side), crate::px_to_mm(src.y, side))
}

pub async fn scan_offset_nozzles() -> crate::Result<()> {
  use crate::camera::{CameraSide, CaptureArgs, capture};
  use crate::head::{HeadMoveTo, move_wait as move_head};
  use crate::nozzle::move_wait as move_nozzle;

  let mut current = OffsetsToHead::load();
  let (cam_x, cam_y) = crate::position::Position::CameraFront.get_xy()?;

  let mut cargs = CaptureArgs::flash();
  cargs.brightness_prec = Some(0.99);
  cargs.flash_inner = Some(false);

  for nozzle_id in 1..=NOZZLE_COUNT {
    let expected_offset_x = EXPECTED_NOZZLE_OFFSET_X * (nozzle_id as f32 - 4.5);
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

    let image_width = image.width() as f32; // To make it a center point.
    let Some(center_point) =
      find_nozzle(image).map(|p| convert_to_center_mm(p, image_width, CameraSide::Front))
    else {
      log::warn!("Could not find nozzle {nozzle_id}. Skipping");
      continue;
    };

    let offset_x = expected_offset_x - center_point.x;
    let offset_y = expected_offset_y + center_point.y;

    move_nozzle(nozzle_id as u8, 8.0, None, None).await?;
    move_head(HeadMoveTo::new(
      cam_x + offset_x,
      cam_y + offset_y,
      crate::head::Align::Center,
    ))
    .await?;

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
