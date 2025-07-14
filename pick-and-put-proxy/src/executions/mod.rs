mod camera;
mod conveyor;
mod feeder;
mod movement;
mod nozzle;
mod program;

pub use movement::initialize as movement_initialize;
pub use nozzle::initialize as nozzle_initialize;

use std::{collections::BTreeMap, ops::Deref, time::Duration};

use log::debug;
use pick_and_put_lib::{
  MaybeTag, PnpError,
  messages::{CapturedImage, CapturedNozzles, Errored},
  requests::{HeadMoveTo, NozzleAction, NozzleMoveTo, Request},
};
use tokio::time::sleep;

use crate::{
  RawImage, SimpleWs,
  offsets::{BACK_CAM_POS, nozzle_offset_x},
};

pub async fn execute_command(
  ws: &mut SimpleWs<'_>,
  req: &MaybeTag<Request>,
) -> Result<(), PnpError> {
  debug!("Executing command: {req:?}");

  match req.deref() {
    Request::ConveyorMove(cmd) => {
      let resp = conveyor::conveyor_move(cmd).await?;
      ws.respond_to(req, resp).await?;
    }
    Request::ConveyorSetTrackSize(cmd) => {
      let resp = conveyor::conveyor_set_track_size(cmd).await?;
      ws.respond_to(req, resp).await?;
    }
    Request::ConveyorAction(cmd) => {
      let resp = conveyor::conveyor_action(cmd).await?;
      ws.respond_to(req, resp).await?;
    }
    Request::NozzleGetStatus(_cmd) => {
      let resp = nozzle::get_status().await?;
      ws.respond_to(req, resp).await?;
    }
    Request::NozzleRotate(cmd) => {
      let resp = nozzle::rotate(cmd).await?;
      ws.respond_to(req, resp).await?;
    }
    Request::NozzleAction(cmd) => {
      let resp = nozzle::action(cmd).await?;
      ws.respond_to(req, resp).await?;
    }
    Request::NozzleMoveTo(cmd) => {
      let resp = nozzle::move_to_wait(cmd).await?;
      ws.respond_to(req, resp).await?;
    }
    Request::FeederAction(cmd) => {
      feeder::feeder_action(cmd).await?;
    }
    Request::CameraCapture(args) => {
      let image = camera::capture_image(args).await?;
      let image: CapturedImage = image.try_into()?;
      ws.respond_to(req, image).await?;
    }
    Request::CameraCaptureAllNozzles(args) => {
      let start_x = nozzle_offset_x(BACK_CAM_POS.0, 1)?;
      let end_x = nozzle_offset_x(BACK_CAM_POS.0, 8)?;

      println!("Moveing to {start_x} {}", BACK_CAM_POS.1);
      movement::move_to_fast_wait(start_x + 5.0, BACK_CAM_POS.1).await?;
      println!("Waiting");
      movement::move_to(end_x, BACK_CAM_POS.1, 80.0, 1500.0).await?;

      let mut images: [Result<RawImage, PnpError>; 8] = [const { Err(PnpError::Unreachable) }; 8];
      for i in 0..=7 {
        let id = i + 1;
        if let Err(e) = nozzle::move_to(&NozzleMoveTo::to(id, 800)).await {
          log::error!("Error in nozzle down camera seq: {e:?}");
        };

        sleep(Duration::from_millis(60)).await;
        images[i as usize] = camera::capture_image(&args.args).await;
        nozzle::move_to(&NozzleMoveTo::up(id)).await?;
      }

      let mut map = BTreeMap::new();
      for (index, result) in images.into_iter().enumerate() {
        match result {
          Ok(img) => {
            map.insert(index as u8 + 1, img.try_into()?);
          }
          Err(e) => {
            log::error!("Error capturing image for nozzle {index}: {e:?}");
            ws.respond_to(req, Errored::from(e)).await?;
          }
        }
      }

      ws.respond_to(req, CapturedNozzles::new(map)).await?
    }

    Request::CameraCaptureFeeder(_camera_capture_feeder) => todo!(),
    Request::CameraCaptureAllFeederQr(_camera_capture_all_feeder_qr) => todo!(),

    Request::HeadMoveTo(HeadMoveTo {
      x,
      y,
      speed,
      acceleration,
    }) => {
      movement::move_to(*x, *y, *speed, *acceleration).await?;
      let position = movement::wait_until_position(*x, *y).await?;
      ws.respond_to(req, position).await?;
    }
    Request::HeadGetPosition(args) => {
      if args.initialize {
        movement::initialize().await?;
      }

      let initial_pos = movement::get_position().await?;
      ws.respond_to(req, initial_pos).await?;
    }
    Request::PickUpFromPosition(args) => {
      let transformed_x = nozzle_offset_x(args.x, args.nozzle_id)?;
      let initial_pos = movement::move_to_fast_wait(transformed_x, args.y).await?;

      let cmd_down = NozzleMoveTo::to(args.nozzle_id, 0).with_speed(args.nozzle_down_speed);
      nozzle::move_to(&cmd_down).await?;
      nozzle::action(&NozzleAction::suck_start(args.nozzle_id)).await?;

      let cmd_up = NozzleMoveTo::up(args.nozzle_id).with_speed(args.nozzle_up_speed);
      nozzle::move_to(&cmd_up).await?;

      ws.respond_to(req, initial_pos).await?;
    }
    Request::PickUpFromFeeder(_args) => {
      todo!()
    }
    Request::PlaceDownAtPosition(_cmd) => {
      todo!()
    }
    Request::ActiveProgramSet(program) => {
      program::replace_program(program).await?;
      let resp = program::get_status().await?;
      ws.respond_to(req, resp).await?;
    }
    Request::ActiveProgramGetStatus(..) => {
      let resp = program::get_status().await?;
      ws.respond_to(req, resp).await?;
    }
    Request::ActiveProgramGetSteps(..) => {
      let resp = program::get_steps().await?;
      ws.respond_to(req, resp).await?;
    }
    Request::ActiveProgramToStep(arg) => {
      program::set_current_step(arg.step).await?;
      let resp = program::get_status().await?;
      ws.respond_to(req, resp).await?;
    }
    Request::ActiveProgramStart(_cmd) => {
      program::set_paused(false).await?;
      program::program_run(ws, req).await?;
    }
    Request::ActiveProgramPause(..) => todo!(),
    Request::ActiveProgramStepOnce(..) => {
      program::set_paused(false).await?;
      program::program_step_once(ws, req).await?;
      program::set_paused(true).await?;
    }
  }

  Ok(())
}
