use std::collections::BTreeMap;
use std::time::Duration;

use tokio::time::sleep;

use crate::PnpError;
use crate::position::Position;

use super::super::{camera, head, nozzle};
use super::{CameraSide, CaptureArgs, CapturedImage};

pub async fn capture_nozzle(
  nozzle_id: u8,
  side: CameraSide,
  args: CaptureArgs,
  speed_prec: f32,
) -> crate::Result<CapturedImage> {
  let (cam_x, cam_y) = match side {
    CameraSide::Back => Position::CameraBack.into_xy()?,
    CameraSide::Front => Position::CameraFront.into_xy()?,

    side => {
      return Err(PnpError::BadRequest(format!(
        "Invalid {side:?} must be back/front"
      )));
    }
  };

  head::move_and_wait(
    &head::HeadMoveTo::new_nozzle(cam_x, cam_y, nozzle_id).with_speed_prec(speed_prec),
  )
  .await?;

  // Do not await the image result just yet. Always down and up the nozzle!
  nozzle::move_to(&nozzle::NozzleMoveTo::to(nozzle_id, 800)).await?;

  sleep(Duration::from_millis(60)).await;

  let image = camera::capture(side, &args).await;
  nozzle::move_to(&nozzle::NozzleMoveTo::up(nozzle_id)).await?;

  image
}

pub async fn capture_all_nozzles(
  side: CameraSide,
  args: CaptureArgs,
) -> crate::Result<BTreeMap<u8, CapturedImage>> {
  let (cam_x, cam_y) = match side {
    CameraSide::Back => Position::CameraBack.into_xy()?,
    CameraSide::Front => Position::CameraFront.into_xy()?,

    side => {
      return Err(PnpError::BadRequest(format!(
        "Invalid {side:?} must be back/front"
      )));
    }
  };

  head::move_and_wait(&head::HeadMoveTo::new_nozzle(cam_x, cam_y, 1)).await?;

  let move_to = head::HeadMoveTo::new_nozzle(cam_x, cam_y, 8)
    .with_speed(80.0)
    .with_accel(1500.0);

  head::move_to(&move_to).await?;

  let mut images: [Result<CapturedImage, PnpError>; 8] = [const { Err(PnpError::Unreachable) }; 8];
  for i in 0..=7 {
    let id = i + 1;
    if let Err(e) = nozzle::move_to(&nozzle::NozzleMoveTo::to(id, 800)).await {
      log::error!("Error in nozzle down camera seq: {e:?}");
    };

    sleep(Duration::from_millis(60)).await;
    images[i as usize] = camera::capture(side, &args).await;
    nozzle::move_to(&nozzle::NozzleMoveTo::up(id)).await?;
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
