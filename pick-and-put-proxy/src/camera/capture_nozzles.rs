use std::collections::BTreeMap;

use image::GrayImage;

use crate::PnpError;
use crate::head::move_wait;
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
  let z_offset = args.z_offset.unwrap_or(0.).clamp(-12., 12.);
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
  let (cam_x, cam_y) = match side {
    CameraSide::Back => Position::CameraBack.into_xy()?,
    CameraSide::Front => Position::CameraFront.into_xy()?,

    side => {
      return Err(PnpError::BadRequest(format!(
        "Invalid {side:?} must be back/front"
      )));
    }
  };

  let z_offset = args.z_offset.unwrap_or(0.).clamp(-12., 12.);

  // Sweep across all nozzles in once go
  // FIXME: move this to triggered capture
  move_wait(head::HeadMoveTo::new_nozzle(cam_x, cam_y, 1)).await?;
  let move_to = head::HeadMoveTo::new_nozzle(cam_x, cam_y, 8)
    .with_speed(80.0)
    .with_accel(1500.0);

  head::move_wait(move_to).await?;

  // TODO: handle this with triggered capture
  let nozzleman = get_nozzleman().await;
  let mut images: [Result<GrayImage, PnpError>; 8] = [const { Err(PnpError::Unreachable) }; 8];
  for i in 0..=7 {
    let id = i + 1;

    nozzleman.move_nozzle(id, 8. + z_offset, None, None).await?;
    nozzleman.wait_for_idle().await?;

    // if let Err(e) = nozzle::move_to(&nozzle::NozzleMoveTo::to(id, 800)).await {
    //   log::error!("Error in nozzle down camera seq: {e:?}");
    // };

    images[i as usize] = camera::capture(side, &args).await;

    nozzleman
      .move_nozzle(id, 20. + z_offset, None, None)
      .await?;
  }

  let mut map = BTreeMap::new();
  for (index, result) in images.into_iter().enumerate() {
    match result {
      Ok(img) => {
        map.insert(index as u8 + 1, img);
      }
      Err(e) => {
        log::error!("Error capturing image for nozzle {index}: {e:?}");
      }
    }
  }

  Ok(map)
}
