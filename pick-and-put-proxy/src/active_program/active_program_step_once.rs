use image::Rgba;
use imageproc::image::GrayImage;
use pick_and_put_lib::computer_vision::find_fiducial;

use crate::{
  PnpError,
  database::{self, DatabaseEntryDb},
  format_aplog,
  position::Position,
  px_to_mm,
};

use super::ActiveProgramNext;

pub async fn active_program_step_once() -> crate::Result<()> {
  let mut active = super::ACTIVE_PROGRAM
    .get()
    .await
    .ok_or(crate::PnpError::NoActiveProgram)?;

  let (pcb_width, pcb_height) = active.program.board_size;

  match active.next {
    ActiveProgramNext::Initialize => {
      crate::conveyor::conveyor_action(&crate::conveyor::ConveyorAction::Unblock).await?;
      crate::conveyor::conveyor_action(&crate::conveyor::ConveyorAction::Lower).await?;
      crate::conveyor::conveyor_set_track_size(pcb_height + 1.0).await?;

      crate::nozzle::reset().await?;
      crate::head::initialize(false).await?;

      active.next = ActiveProgramNext::ConveyerMove;
    }

    ActiveProgramNext::ConveyerMove => {
      use crate::conveyor::{
        ConveyorAction as Action, ConveyorMoveArgs, conveyor_action, move_and_wait,
      };

      conveyor_action(&Action::Unblock).await?;
      conveyor_action(&Action::Lower).await?;
      // 125mm is the length of the blocking element. We want to move the PCB just after the blocker.
      // move_and_wait(&[1, 2, 3], &ConveyorMoveArgs::new(pcb_width as i16 + 125)).await?;
      move_and_wait(&[1, 2, 3], &ConveyorMoveArgs::new(pcb_width as i16 + 250)).await?;

      conveyor_action(&Action::Block).await?;
      move_and_wait(&[1, 2, 3], &ConveyorMoveArgs::new(pcb_width as i16 * 3)).await?;

      conveyor_action(&Action::Raise).await?;

      active.matrix_pcb = None;
      active.next = ActiveProgramNext::DetectMatrix;
    }
    ActiveProgramNext::RealignCurrent => {
      use crate::conveyor::{
        ConveyorAction as Action, ConveyorMoveArgs, conveyor_action, move_and_wait,
      };

      conveyor_action(&Action::Lower).await?;
      move_and_wait(&[1, 2], &ConveyorMoveArgs::new_step(-50, 1.0)).await?;

      conveyor_action(&Action::Block).await?;
      move_and_wait(&[1, 2], &ConveyorMoveArgs::new_step(50, 1.5)).await?;
      conveyor_action(&Action::Raise).await?;

      active.matrix_pcb = None;
      active.next = ActiveProgramNext::DetectMatrix;
    }

    ActiveProgramNext::DetectMatrix => {
      step_detect_matrix(&mut active).await?;
      active.next = ActiveProgramNext::Step { step: 0 };
    }

    ActiveProgramNext::RetrySteps {
      ref steps,
      return_to,
    } => {
      let mut steps = steps.clone();
      let _ignore = step_step(&mut active, steps.pop().unwrap()).await?;

      if steps.is_empty() {
        // If this was the last step, we will return to the step that called us.
        active.next = ActiveProgramNext::Step { step: return_to };
      } else {
        // If there are more steps to retry, we will retry the next one.
        active.next = ActiveProgramNext::RetrySteps { steps, return_to };
      }
    }

    ActiveProgramNext::Step { step } => {
      active.next = step_step(&mut active, step).await?;
    }

    ActiveProgramNext::ConfirmPlacedComponent {
      comp_def_id,
      return_to,
    } => {
      database::CompDef::db_mod(&comp_def_id, |f| {
        // TODO: Better way of determining which to confirm?
        if let Some(ref mut params) = f.tray_params {
          params.confirmed = Some(true);
        }

        if let Some(ref mut params) = f.tray_params {
          params.confirmed = Some(true);
        }
      })?;

      active.next = ActiveProgramNext::Step { step: return_to };
    }
  };

  super::ACTIVE_PROGRAM.set(Some(active)).await;

  Ok(())
}

async fn step_step(
  active: &mut super::ActiveProgram,
  index: usize,
) -> crate::Result<ActiveProgramNext> {
  let Some(step) = active.steps.get(index).cloned() else {
    return Err(crate::PnpError::UnexpectedError(format!(
      "No step at index {index}"
    )));
  };

  Ok(step.run(active, index).await?.unwrap_or_else(|| {
    if index + 1 < active.steps.len() {
      ActiveProgramNext::Step { step: index + 1 }
    } else {
      ActiveProgramNext::ConveyerMove
    }
  }))
}

async fn step_detect_matrix(active: &mut super::ActiveProgram) -> crate::Result<()> {
  use crate::head::{HeadMoveTo, move_and_wait};
  use nalgebra::Vector2;

  let pcb_width = active.program.board_size.0;
  let pcb_height = active.program.board_size.1;

  // Origin are both set to absolute machine coordinates.
  // Dataset A = The expected places to find the fiducials.
  let mut dataset_a: Vec<Vector2<f32>> = Vec::new();
  // Dataset B = The actual places we find the fiducials.
  let mut dataset_b: Vec<Vector2<f32>> = Vec::new();

  for (on_pcb_x, on_pcb_y) in &active.program.fiducials {
    // Add to dataset A what we expect
    dataset_a.push(Vector2::new(*on_pcb_x, *on_pcb_y));

    let (x, y) = Position::OnPcb {
      pcb_width,
      pcb_height,
      x: *on_pcb_x,
      y: *on_pcb_y,
    }
    .into_xy()?;

    move_and_wait(&HeadMoveTo {
      x,
      y,
      align: crate::head::Align::CamRight,
      ..Default::default()
    })
    .await?;

    let image: GrayImage = crate::camera::capture(
      crate::CameraSide::Right,
      &crate::camera::CaptureArgs {
        brightness_prec: Some(0.2),
        flash_middle: Some(false),
        flash_inner: Some(false),
        flash_outer: Some(true),
      },
    )
    .await?
    .try_into()?;

    let image_size = image.width() as f32;
    let on_image_xy =
      find_fiducial(&image.clone().into()).ok_or(PnpError::FailedFiducialDetection { x, y })?;

    format_aplog!("Fiducial found at {on_image_xy:?}")
      .with_image(image.clone())
      .with_step(ActiveProgramNext::DetectMatrix)
      .with_drawn(|img| {
        use imageproc::drawing::*;

        draw_filled_circle_mut(
          img,
          (on_image_xy.x as i32, on_image_xy.y as i32),
          6,
          Rgba([255, 0, 0, 255]),
        );

        draw_filled_circle_mut(
          img,
          (image_size as i32 / 2, image_size as i32 / 2),
          6,
          Rgba([0, 255, 0, 255]),
        );
      })
      .publish();

    // let mut dyn_image: DynamicImage = image.into();
    // draw_cross_mut(
    //   &mut dyn_image,
    //   Rgba([0, 255, 0, 255]),
    //   on_image_xy.x as i32,
    //   on_image_xy.y as i32,
    // );
    // publish_scanned(dyn_image, format!("fiducial-{on_pcb_x}-{on_pcb_y}"));

    // XY Where origin is machine origin
    let fiducial_xy = Vector2::new(
      *on_pcb_x + px_to_mm(on_image_xy.x - image_size / 2.0, crate::CameraSide::Right),
      *on_pcb_y + px_to_mm(on_image_xy.y - image_size / 2.0, crate::CameraSide::Right),
    );

    // Found fiducial, add to dataset B
    dataset_b.push(fiducial_xy);
  }

  let matrix = crate::vision::get_matrix(&dataset_a, &dataset_b);

  log::info!("Matrix: {matrix}");
  format_aplog!("PCB Matrix: {matrix}")
    .with_step(ActiveProgramNext::DetectMatrix)
    .publish();

  // Check with the matrix the first fiducial again
  for fiducial in &active.program.fiducials[0..1] {
    let fiducial = nalgebra::Point2::new(fiducial.0, fiducial.1);
    let fiducial = matrix.transform_point(&fiducial);
    let (x, y) = Position::OnPcb {
      pcb_width,
      pcb_height,
      x: fiducial.x,
      y: fiducial.y,
    }
    .into_xy()?;

    move_and_wait(&HeadMoveTo {
      x,
      y,
      align: crate::head::Align::CamRight,
      ..Default::default()
    })
    .await?;

    let image: GrayImage = crate::camera::capture(
      crate::CameraSide::Right,
      &crate::camera::CaptureArgs {
        brightness_prec: Some(0.2),
        flash_middle: Some(false),
        flash_inner: Some(false),
        flash_outer: Some(true),
      },
    )
    .await?
    .try_into()?;

    let image_size = image.width() as f32;
    let on_image_xy =
      find_fiducial(&image.clone().into()).ok_or(PnpError::FailedFiducialDetection {
        x: fiducial.x,
        y: fiducial.y,
      })?;

    format_aplog!("Fiducial rechecked at {on_image_xy:?}")
      .with_image(image.clone())
      .with_step(ActiveProgramNext::DetectMatrix)
      .with_drawn(|img| {
        use imageproc::drawing::*;

        draw_filled_circle_mut(
          img,
          (on_image_xy.x as i32, on_image_xy.y as i32),
          6,
          Rgba([255, 0, 0, 255]),
        );

        draw_filled_circle_mut(
          img,
          (image_size as i32 / 2, image_size as i32 / 2),
          6,
          Rgba([0, 255, 0, 255]),
        );
      })
      .publish();
  }

  active.matrix_pcb = Some(matrix);

  Ok(())
}
