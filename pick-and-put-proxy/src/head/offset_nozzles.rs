use pick_and_put_lib::computer_vision::find_nozzle;

use crate::{
  camera::routes::px_to_mm,
  head::{NOZZLE_COUNT, get_moveman},
  nozzle::get_nozzleman,
};

#[derive(Default, Debug, Clone, Copy, serde::Deserialize, serde::Serialize)]
pub struct OffsetNozzle {
  /// The X offset oposed to the head center
  pub x: f32,
  /// The Y offset oposed to the head center
  pub y: f32,
}

#[derive(Default, Debug, Clone, Copy, serde::Deserialize, serde::Serialize)]
pub struct OffsetNozzles {
  pub nozzles: [OffsetNozzle; super::NOZZLE_COUNT],
}

impl OffsetNozzles {
  const KEY: &str = "offset_nozzles";

  pub fn get() -> Self {
    let slice = crate::keyspace::get_singleton_partition()
      .get(Self::KEY)
      .expect("Could not get feeders attached");

    if let Some(bytes) = slice {
      crate::keyspace::deserialize(&bytes).expect("Could not deserialize feeders attached")
    } else {
      Self::default()
    }
  }

  pub fn set(&mut self, id: usize, x: f32, y: f32) {
    self.nozzles[id] = OffsetNozzle { x, y };
  }

  pub fn save(&self) {
    let slice = crate::keyspace::serialize(self).expect("Could not serialize feeders attached");
    crate::keyspace::get_singleton_partition()
      .insert(Self::KEY, slice)
      .expect("Could not save feeders attached");
  }
}

/// The expected offset per nozzle
const EXPECTED_OFFSET_X: f32 = -21.0;

pub async fn scan_offset_nozzles() -> crate::Result<()> {
  use crate::camera::{CameraSide, CaptureArgs, capture};
  use crate::head::{HeadMoveTo, move_wait};
  use crate::utils::QuickConversions;

  let mut current = OffsetNozzles::get();

  for nozzle_id in 0..NOZZLE_COUNT {
    let expected_offset_x = EXPECTED_OFFSET_X * (nozzle_id as f32 - 4.5);
    let expected_offset_y = 0.45;
    move_wait(HeadMoveTo::new(
      319.0 + expected_offset_x,
      7.0 + expected_offset_y, // Nozzle offset y
      crate::head::Align::Center,
    ))
    .await?;

    let image = capture(CameraSide::Front, &CaptureArgs::flash()).await?;
    let image_width = image.width() as f32; // To make it a center point.

    let Some(center_point) = find_nozzle(image)
      .map(|p| p.into_center_xy(image_width))
      .map(|p| p.into_to_mm(CameraSide::Front))
    else {
      log::warn!("Could not find nozzle {nozzle_id}. Skipping");
      continue;
    };
    let offset_x = center_point.x + expected_offset_x;
    let offset_y = center_point.y + expected_offset_y;

    move_wait(HeadMoveTo::new(
      319.0 + offset_x,
      7.0 + offset_y,
      crate::head::Align::Center,
    ))
    .await?;

    let image = capture(CameraSide::Front, &CaptureArgs::flash()).await?;
    let second_scan = find_nozzle(image)
      .map(|p| p.into_center_xy(image_width))
      .map(|p| p.into_to_mm(CameraSide::Front))
      .ok_or(crate::PnpError::UnexpectedError(format!(
        "Second scan failed {nozzle_id}. Skipping"
      )))?;

    if second_scan.x > 1.0 || second_scan.y.abs() > 1.0 {
      log::warn!(
        "Second scan out of bounds {nozzle_id} x: {}, y: {}. Skipping",
        second_scan.x,
        second_scan.y
      );
      continue;
    }

    current.set(nozzle_id, offset_x, offset_y);
  }

  current.save();
  log::info!("Offset nozzles saved:\n{current:#?}");

  Ok(())
}
