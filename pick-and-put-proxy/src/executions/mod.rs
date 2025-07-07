mod camera;
mod conveyor;
mod feeder;
mod movement;
mod nozzle;

pub use movement::initialize as movement_initialize;
pub use nozzle::initialize as nozzle_initialize;

use std::{ops::Deref, time::Duration};

use log::debug;
use pick_and_put_lib::{
  MaybeTag, PnpError,
  messages::CapturedImage,
  requests::{MoveTo, Nozzle, NozzleTo, Position, Request},
};
use tokio::{fs, time::sleep};

use crate::{
  RawImage, SimpleWs,
  offsets::{BACK_CAM_POS, nozzle_offset_x},
};

pub async fn execute_command(
  mut ws: SimpleWs<'_>,
  req: &MaybeTag<Request>,
) -> Result<(), PnpError> {
  debug!("Executing command: {req:?}");

  match req.deref() {
    Request::Conveyor(cmd) => {
      let resp = conveyor::conveyor_execute(cmd).await?;
      ws.respond_to(req, resp).await
    }

    Request::Nozzle(cmd) => {
      let resp = nozzle::nozzle_execute(cmd).await?;
      ws.respond_to(req, resp).await
    }

    Request::NozzleTo(cmd) => {
      let resp = nozzle::nozzle_to_wait(cmd).await?;
      ws.respond_to(req, resp).await
    }

    Request::Feeder(cmd) => {
      feeder::feeder_execute(cmd).await?;
      Ok(())
    }

    Request::CameraCapture(args) => {
      let image = camera::capture_image(args).await?;
      let image: CapturedImage = image.into();
      fs::write("./outf.png", &image.png).await.unwrap();

      ws.respond_to(req, image).await?;
      Ok(())
    }

    Request::CameraCaptureNozzles(args) => {
      let start_x = nozzle_offset_x(BACK_CAM_POS.0, 1)?;
      let end_x = nozzle_offset_x(BACK_CAM_POS.0, 8)?;

      movement::move_to_fast_wait(start_x + 5.0, BACK_CAM_POS.1).await?;
      movement::move_to(end_x, BACK_CAM_POS.1, 80.0, 1500.0).await?;

      let mut images: [Result<RawImage, PnpError>; 8] = [const { Err(PnpError::Unreachable) }; 8];
      for i in 0..=7 {
        let id = i + 1;
        if let Err(e) = nozzle::nozzle_to(&NozzleTo::to(id, 800)).await {
          log::error!("Error in nozzle down camera seq: {e:?}");
        };

        sleep(Duration::from_millis(60)).await;
        images[i as usize] = camera::capture_image(&args.args).await;
        nozzle::nozzle_to(&NozzleTo::up(id)).await?;
      }

      for (index, result) in images.into_iter().enumerate() {
        match result {
          Ok(img) => {
            let mut image: CapturedImage = img.into();
            image.nozzle_id = Some(index as u8 + 1);
            ws.respond_to(req, image).await?;
          }
          Err(e) => {
            log::error!("Error capturing image for nozzle {index}: {e:?}");
            ws.respond_to(req, e).await?;
          }
        }
      }

      Ok(())
    }

    Request::MoveTo(MoveTo {
      x,
      y,
      speed,
      acceleration,
      wait_until,
    }) => {
      let position = movement::move_to(*x, *y, *speed, *acceleration).await?;
      if *wait_until {
        let position = movement::wait_until_position(*x, *y).await?;
        ws.respond_to(req, position).await?;
      } else {
        ws.respond_to(req, position).await?;
      }

      Ok(())
    }

    Request::Position(Position::Retreive) => {
      let initial_pos = movement::get_position().await?;
      ws.respond_to(req, initial_pos).await?;
      Ok(())
    }

    Request::Position(Position::Initialize) => {
      movement::initialize().await?;
      Ok(())
    }

    Request::PickUpPosition(args) => {
      let transformed_x = nozzle_offset_x(args.x, args.nozzle_id)?;
      let initial_pos = movement::move_to_fast_wait(transformed_x, args.y).await?;

      let cmd_down = NozzleTo::to(args.nozzle_id, 0).with_speed(args.nozzle_down_speed);
      nozzle::nozzle_to(&cmd_down).await?;

      nozzle::nozzle_execute(&Nozzle::suck(args.nozzle_id)).await?;

      let cmd_up = NozzleTo::up(args.nozzle_id).with_speed(args.nozzle_up_speed);
      nozzle::nozzle_to(&cmd_up).await?;

      ws.respond_to(req, initial_pos).await?;
      Ok(())
    }

    Request::PickUpFeeder(args) => {
      todo!()
    }
    Request::PlaceDown(_cmd) => {
      todo!()
    }
  }
}
