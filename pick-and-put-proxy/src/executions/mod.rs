mod camera;
mod conveyor;
mod feeder;
mod movement;
mod nozzle;
mod pickup;

use std::ops::Deref;

use log::debug;
use pick_and_put_lib::{
  MaybeTag, PnpError,
  messages::CapturedImage,
  requests::{MoveTo, PickUp, Position, Request},
};

use crate::SimpleWs;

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

    Request::Feeder(cmd) => {
      feeder::feeder_execute(cmd).await?;
      Ok(())
    }

    Request::CameraCapture(args) => {
      let image = camera::capture_image(args).await?;
      let image: CapturedImage = image.into();
      ws.respond_to(req, image).await?;
      Ok(())
    }

    Request::CameraCaptureNozzles(args) => {
      let start_x = pickup::nozzle_offset_x(30.0, 0)?;
      movement::move_to_fast(start_x, 300f32).await?;
      movement::wait_until_pos(start_x, 300f32).await?;

      let image = camera::capture_image(&args.args).await?;
      let image: CapturedImage = image.into();
      ws.respond_to(req, image).await?;
      Ok(())
    }

    Request::MoveTo(MoveTo {
      x,
      y,
      speed,
      acceleration,
    }) => {
      let initial_pos = movement::move_to(*x, *y, *speed, *acceleration).await?;
      ws.respond_to(req, initial_pos).await?;
      Ok(())
    }

    Request::Position(Position::Retreive) => {
      let initial_pos = movement::get_position().await?;
      ws.respond_to(req, initial_pos).await?;
      Ok(())
    }

    Request::Position(Position::Initialize) => {
      let initial_pos = movement::initialize().await?;
      ws.respond_to(req, initial_pos).await?;
      Ok(())
    }

    Request::PickUp(PickUp::Position {
      nozzle_id,
      rotation,
      x,
      y,
    }) => {
      let transformed_x = pickup::nozzle_offset_x(*x, *nozzle_id)?;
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
