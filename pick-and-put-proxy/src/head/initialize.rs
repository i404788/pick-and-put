use log::{debug, info};

use crate::{
  camera::{CameraSide, CaptureArgs, capture},
  head::HeadMoveTo,
  px_to_mm, seq,
  udp::get_udp_socket,
  vision::find_fiducial_zero,
};

pub async fn initialize(force: bool) -> crate::Result<()> {
  let moveman = get_moveman().await;

  let pos = HeadPosition::try_from(moveman.status().await?)?;
  if !force && (pos.current_x > 10.0 || pos.current_y > 100.0) {
    info!("Movement already initialized.");
    return Ok(());
  }

  info!("Movement not yet initialized. Moving to zero");

  moveman.home().await?;
  moveman.wait_for_idle().await?;

  // Where we expected the fiducial to be
  let mut expected_x = 34.0;
  let mut expected_y = 518.0;

  info!("Searching for zero fiducial");
  loop {
    debug!("Moving to {expected_x}; {expected_y}");
    super::move_and_wait(&HeadMoveTo::new_center(expected_x, expected_y)).await?;
    let image = capture(CameraSide::Left, &CaptureArgs::flash()).await?;
    let resp = find_fiducial_zero(image.clone())?;

    if let Some(resp) = &resp {
      let center_x = -px_to_mm(resp.x - image.width() as f32 / 2.0, CameraSide::Left);
      let center_y = px_to_mm(resp.y - image.height() as f32 / 2.0, CameraSide::Left);

      if center_x.abs() < 0.05 && center_y.abs() < 0.05 {
      let center_x = -px_to_mm(resp.x - image.width() as f32 / 2.0, CameraSide::Left);
      let center_y = px_to_mm(resp.y - image.height() as f32 / 2.0, CameraSide::Left);

      if center_x.abs() < 0.05 && center_y.abs() < 0.05 {
        info!("Found fiducial at {expected_x}; {expected_y}");
        info!("  with accuracy {center_x}; {center_y}");
        info!("  with accuracy {center_x}; {center_y}");

        break;
      } else {
        info!("Found fiducial at {expected_x} + {center_x}; {expected_y} + {center_y}",);
        info!("Found fiducial at {expected_x} + {center_x}; {expected_y} + {center_y}",);

        expected_x -= center_x;
        expected_y -= center_y;
        expected_x -= center_x;
        expected_y -= center_y;
      }
    } else {
      info!("No fiducial found. Moving 2mm to the right and down");

      expected_x += 2.0;
      expected_y += -2.0;
    }

    // if expected_y > 525.0 || expected_x < 450.0 {
    //   log::error!("Failed to find fiducial zero after several attempts.");
    //   image.save("failed.png").unwrap();

    //   return Err(crate::PnpError::MachineError(
    //     "Failed to find fiducial zero".to_string(),
    //   ));
    // }

    debug!("Feducial not found, moving to {expected_x}; {expected_y}");
  }

  moveman.overwrite_position((34.0, 518.0)).await?;
  push_position(moveman.status().await?).await?;

  info!("Movement initialized");
  Ok(())
}
