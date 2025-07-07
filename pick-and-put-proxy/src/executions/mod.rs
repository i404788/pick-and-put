mod camera;
mod conveyor;
mod feeder;
mod movement;
mod nozzle;

pub use movement::initialize;

use core::panic;
use std::{ops::Deref, thread, time::Duration};

use log::debug;
use pick_and_put_lib::{
  MaybeTag, PnpError,
  messages::CapturedImage,
  requests::{MoveTo, Nozzle, PickUp, Position, Request},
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
      nozzle::nozzle_execute(cmd).await?;
      // ws.respond_to(req, resp).await
      Ok(())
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

      println!("From {start_x:?} to {end_x:?}");

      movement::move_to_fast(start_x + 5.0, BACK_CAM_POS.1).await?;
      movement::wait_until_still().await?;

      movement::move_to(end_x, BACK_CAM_POS.1, 80.0, 1500.0).await?;

      let mut images: [Option<RawImage>; 8] = [const { None }; 8];
      for i in 0..=7 {
        let id = i + 1;
        if let Err(e) = nozzle::nozzle_execute(&Nozzle::Position { id, pos: 800 }).await {
          log::error!("Error in nozzle down camera seq: {e:?}");
        };

        sleep(Duration::from_millis(60)).await;
        match camera::capture_image(&args.args).await {
          Err(e) => log::error!("Error in camera seq {i}: {e:?}"),
          Ok(img) => {
            images[i as usize] = Some(img);
          }
        };

        nozzle::nozzle_execute(&Nozzle::Position { id, pos: 2600 }).await?;
      }

      for img in images {
        let image: CapturedImage = img.unwrap().into();
        ws.respond_to(req, image).await?;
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
      let initial_pos = movement::move_to(*x, *y, *speed, *acceleration).await?;
      if *wait_until {
        let position = movement::wait_until_still().await?;
        ws.respond_to(req, position).await?;
      } else {
        ws.respond_to(req, initial_pos).await?;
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

    Request::PickUp(PickUp::Position {
      nozzle_id,
      rotation,
      x,
      y,
    }) => {
      let transformed_x = nozzle_offset_x(*x, *nozzle_id)?;
      let initial_pos = movement::move_to(transformed_x, *y, 150.0, 1500.0).await?;
      println!("Moving to pickup position: {initial_pos:?}");

      Ok(())
    }
    Request::PickUp(_cmd) => {
      todo!()
    }
    Request::PlaceDown(_cmd) => {
      todo!()
    }
  }
}
