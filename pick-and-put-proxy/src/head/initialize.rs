use std::time::Duration;

use imageproc::image::GrayImage;
use log::{debug, info};
use tokio::time::sleep;

use crate::{
  PacketBuilder,
  camera::{CameraSide, CaptureArgs, capture},
  head::HeadMoveTo,
  seq,
  udp::get_udp_socket,
  vision::find_fiducial_zero,
};

use super::{ADDR, PORT};

pub async fn initialize(force: bool) -> crate::Result<()> {
  let udp = get_udp_socket(PORT);

  let _buff = udp.send_recv(ADDR, &[seq(), 0x64]).await?;
  udp.send_recv(ADDR, &[seq(), 0x07, 0, 1, 0, 0]).await?;

  let pos = super::get_position().await?;
  if !force && (pos.current_x > 10.0 || pos.current_y > 100.0) {
    info!("Movement already initialized.");
    return Ok(());
  }

  info!("Movement not yet initialized. Moving to zero");

  // Reset the entire arm to 0; 0
  udp.send_to(ADDR, &[seq(), 0x02]).await?;
  sleep(Duration::from_millis(100)).await;
  super::wait_until_still().await?;

  // Where we expected the fiducial to be
  let mut expected_x = 34.0;
  let mut expected_y = 518.0;

  info!("Searching for zero fiducial");
  loop {
    debug!("Moving to {expected_x}; {expected_y}");
    super::move_and_wait(&HeadMoveTo::new_center(expected_x, expected_y)).await?;

    debug!("Capturing at {expected_x}; {expected_y}");
    let image: GrayImage = capture(CameraSide::Left, &CaptureArgs::flash())
      .await?
      .try_into()?;

    debug!("Finding at {expected_x}; {expected_y}");
    let resp = find_fiducial_zero(image.clone())?;

    if let Some(resp) = &resp {
      if resp.x_mm().abs() < 0.05 && resp.y_mm().abs() < 0.05 {
        info!("Found fiducial at {expected_x}; {expected_y}");
        info!("  with accuracy {}; {}", resp.x_mm(), resp.y_mm());

        break;
      } else {
        info!(
          "Found fiducial at {expected_x} + {}; {expected_y} + {}",
          resp.x_mm() / 2.0,
          resp.y_mm() / 2.0
        );

        expected_x += resp.x_mm() / 2.0;
        expected_y += resp.y_mm() / 2.0;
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

  let cmd = get_overwrite_position_cmd(seq(), 34.0, 518.0);
  udp.send_to(ADDR, &cmd).await?;

  info!("Movement initialized");
  Ok(())
}

/// This command tells the machine where it currently resides.
fn get_overwrite_position_cmd(id: u8, x: f32, y: f32) -> [u8; 13] {
  let mut out: PacketBuilder<13> = PacketBuilder::new();

  out.push(id);
  out.push(0x03);

  out.push(0x01);
  out.push(0x01);
  out.push(0x00);

  out.extend(&x.to_le_bytes());
  out.extend(&y.to_le_bytes());

  out.build()
}
