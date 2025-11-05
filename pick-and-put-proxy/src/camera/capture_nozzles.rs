use std::collections::BTreeMap;

use image::GrayImage;

use crate::PnpError;
use crate::head::{NOZZLE_COUNT, move_wait};
use crate::nozzle::get_nozzleman;
use crate::position::Position;

use super::super::{camera, head};
use super::{CameraSide, CaptureArgs};

pub async fn capture_nozzle(
  nozzle_id: u8,
  side: CameraSide,
  args: CaptureArgs,
  speed_prec: f32,
) -> crate::Result<GrayImage> {
  let (cam_x, cam_y) = match side {
    CameraSide::Back => Position::CameraBack.into_xy()?,
    CameraSide::Front => Position::CameraFront.into_xy()?,

    side => {
      return Err(PnpError::BadRequest(format!(
        "Invalid {side:?} must be back/front"
      )));
    }
  };

  move_wait(head::HeadMoveTo::new_nozzle(cam_x, cam_y, nozzle_id).with_speed_prec(speed_prec))
    .await?;

  #[cfg(feature = "simulate")]
  return camera::capture(side, &args).await;

  let nozzleman = get_nozzleman().await;
  let z_offset = args.z_offset.unwrap_or(0.).clamp(-4., 12.);
  nozzleman
    .move_nozzle(nozzle_id, 8. + z_offset, None, None)
    .await?;
  nozzleman.wait_for_idle().await?;

  let image = camera::capture(side, &args).await;

  nozzleman
    .move_nozzle(nozzle_id, 20. + z_offset, None, None)
    .await?;

  image
}

pub async fn capture_all_nozzles(
  side: CameraSide,
  args: CaptureArgs,
) -> crate::Result<BTreeMap<u8, GrayImage>> {
  use crate::head::HeadMoveTo;
  use protocol::neoden_k1830::camera::*;
  use protocol::neoden_k1830::move_xy::MoveMan;

  let (cam_x, cam_y) = match side {
    CameraSide::Back => Position::CameraBack.into_xy()?,
    CameraSide::Front => Position::CameraFront.into_xy()?,

    side => crate::abort!(ARG, "Invalid {side:?} must be back/front"),
  };

  let z_offset = args.z_offset.unwrap_or(0.).clamp(-4., 12.);

  let move_from = HeadMoveTo::new_nozzle(cam_x - 100.0, cam_y, 1);
  let move_to = HeadMoveTo::new_nozzle(cam_x + 100.0, cam_y, 8)
    .with_speed(80.0)
    .with_accel(1500.0);

  let mut x_triggers = [0f32; NOZZLE_COUNT];
  for nozzle in 0..NOZZLE_COUNT {
    crate::nozzle::move_wait(nozzle as u8, z_offset, None, None).await?;
    let aligned = HeadMoveTo::new_nozzle(cam_x, cam_y, nozzle as u8);
    x_triggers[nozzle] = aligned.x;
  }

  let mut cameraman = CameraMan::new(side.into()).await;
  let moveman = MoveMan::new().await?;

  if let CameraResp::Status { ready: 0, .. } = cameraman.status().await.unwrap() {
    cameraman.toggle_ready().await;
    tokio::time::sleep(tokio::time::Duration::from_millis(100)).await;
  }

  head::move_wait(move_from).await?;
  moveman.set_trigger_x(x_triggers).await?;
  head::move_ignore(move_to).await?;

  let brightness = args.brightness();
  let (outer, middle, inner) = args.flashes();
  cameraman
    .capture_on_position_trigger(brightness, outer, middle, inner, Some(240))
    .await?;

  let mut map = BTreeMap::new();
  for trigger in 0..NOZZLE_COUNT {
    let frame = cameraman.fetch_image(trigger as u8, 240).await.unwrap();
    let size = frame.1 as u32;

    let status = moveman.status().await.unwrap();
    println!("Capture at Move {status:?}");

    let mut gray_image = GrayImage::from_vec(size, size, frame.0).ok_or(
      crate::PnpError::ImageConversion("Could not deserialize image".to_string()),
    )?;

    camera::side_aware_flip::side_aware_flip(side, &mut gray_image);
    map.insert(trigger as u8 + 1, gray_image);
  }

  Ok(map)
}
