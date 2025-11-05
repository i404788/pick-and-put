use std::collections::BTreeMap;

use image::GrayImage;
use protocol::neoden_k1830::move_xy::Waypoint;

use crate::PnpError;
use crate::camera::get_cameraman;
use crate::head::{NOZZLE_COUNT, get_moveman, move_wait};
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

  let z = 8. + args.z_offset.unwrap_or(0.).clamp(-4., 12.);

  let move_from = HeadMoveTo::new_nozzle(cam_x - 50.0, cam_y, 8);
  let move_to: Waypoint = HeadMoveTo::new_nozzle(cam_x + 50.0, cam_y, 1)
    .with_speed(100.0)
    .with_accel(1500.0)
    .try_into()?;

  head::move_wait(move_from).await?;

  let mut x_triggers = [0f32; NOZZLE_COUNT];
  for nozzle in 1..=NOZZLE_COUNT {
    crate::nozzle::move_wait(nozzle as u8, z, None, None).await?;
    let aligned: Waypoint = HeadMoveTo::new_nozzle(cam_x, cam_y, nozzle as u8).try_into()?;
    x_triggers[NOZZLE_COUNT - nozzle] = aligned.position.0;
  }

  println!("trigger: {x_triggers:?}");

  let mut cameraman = get_cameraman(side).await.lock().await;
  let moveman = get_moveman().await;

  if let CameraResp::Status { ready: 0, .. } = cameraman.status().await.unwrap() {
    cameraman.toggle_ready().await;
    tokio::time::sleep(tokio::time::Duration::from_millis(100)).await;
  }

  moveman.set_trigger_x(x_triggers).await?;
  moveman.move_xy(move_to).await?;

  let c_size = 480;
  let brightness = args.brightness();
  let (outer, middle, inner) = args.flashes();
  cameraman
    .capture_on_position_trigger(brightness, outer, middle, inner, Some(c_size))
    .await?;

  crate::nozzle::zero_wait().await?;

  let mut map = BTreeMap::new();
  for trigger in 1..=NOZZLE_COUNT {
    let frame = cameraman.fetch_image(trigger as u8 - 1, c_size).await?;
    let size = frame.1 as u32;

    let status = moveman.status().await.unwrap();
    println!("Capture at Move {status:?}");

    let mut gray_image = GrayImage::from_vec(size, size, frame.0).ok_or(
      crate::PnpError::ImageConversion("Could not deserialize image".to_string()),
    )?;

    camera::side_aware_flip::side_aware_flip(side, &mut gray_image);
    map.insert(trigger as u8, gray_image);
  }

  Ok(map)
}
