use std::time::Duration;

use image::Rgba;
use pick_and_put_lib::computer_vision::find_fiducial;
use protocol::neoden_k1830::conveyor::NeodenConveyorCommand;

use crate::{
  PnpError, conveyor::get_conveyorman, format_aplog, head::move_wait, nozzle::get_nozzleman,
  position::Position, px_to_mm,
};

use super::ActiveProgramNext;

pub async fn active_program_step_once() -> crate::Result<()> {
  let mut active = super::ACTIVE_PROGRAM.write().await;
  let active = active.as_mut().ok_or(PnpError::NoActiveProgram)?;

  let (pcb_width, pcb_height) = active.board_size_transformed();

  match active.next {
    ActiveProgramNext::Initialize => {
      // FIXME: seems like there might be a deadlock here or in to continuous
      crate::conveyor::conveyor_action(&crate::conveyor::ConveyorAction::Unblock).await?;
      crate::conveyor::conveyor_action(&crate::conveyor::ConveyorAction::Lower).await?;

      crate::conveyor::conveyor_set_track_size(pcb_height + 0.25).await?;

      let nozzleman = get_nozzleman().await;
      nozzleman.reset().await?;

      crate::head::initialize(false).await?;

      active.next = ActiveProgramNext::ConveyerMove;
    }

    ActiveProgramNext::ConveyerMove => {
      let conveyorman = get_conveyorman().await;

      tokio::time::timeout(Duration::from_secs(5), conveyorman.load_pcb(pcb_width))
        .await
        .map_err(|_| crate::PnpError::UnexpectedError("Timeout loading pcb".to_string()))??;

      active.matrix_pcb = None;
      active.next = ActiveProgramNext::DetectMatrix;
    }
    ActiveProgramNext::RealignCurrent => {
      let conveyorman = get_conveyorman().await;

      conveyorman
        .command(NeodenConveyorCommand::SetClamp { pressure: 0. })
        .await?;

      // FIXME: we don't know how to go back
      // move_and_wait(&[1, 2], &ConveyorMoveArgs::new_step(-50, 1.0)).await?;

      conveyorman
        .command(NeodenConveyorCommand::SetBlock {
          state: protocol::neoden_k1830::conveyor::BlockState::Block,
        })
        .await?;

      conveyorman.move_track(1, 50.).await?;
      conveyorman.move_track(2, 50.).await?;
      // conveyorman.command(NeodenConveyorCommand::Move { tack_id: 1, torque: , steps: (), speed: (), accel: () })
      conveyorman.wait_until_idle().await?;

      conveyorman
        .command(NeodenConveyorCommand::SetBlock {
          state: protocol::neoden_k1830::conveyor::BlockState::Unblock,
        })
        .await?;
      // conveyor_action(&Action::Raise).await?;

      active.matrix_pcb = None;
      active.next = ActiveProgramNext::DetectMatrix;
    }

    ActiveProgramNext::DetectMatrix => {
      step_detect_matrix(active).await?;
      active.next = ActiveProgramNext::Step { step: 0 };
    }

    ActiveProgramNext::RetrySteps {
      ref steps,
      return_to,
    } => {
      let mut steps = steps.clone();
      let _ignore = step_step(active, steps.pop().unwrap()).await?;

      if steps.is_empty() {
        // If this was the last step, we will return to the step that called us.
        active.next = ActiveProgramNext::Step { step: return_to };
      } else {
        // If there are more steps to retry, we will retry the next one.
        active.next = ActiveProgramNext::RetrySteps { steps, return_to };
      }
    }

    ActiveProgramNext::Step { step } => {
      active.next = step_step(active, step).await?;
    }

    ActiveProgramNext::ConfirmPlacedComponent { placedown_step, .. } => {
      active.next = if placedown_step + 1 < active.steps.len() {
        ActiveProgramNext::Step {
          step: placedown_step + 1,
        }
      } else {
        ActiveProgramNext::ConveyerMove
      };
    }
  };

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
  use crate::head::HeadMoveTo;
  use nalgebra::Vector2;

  let (pcb_width, pcb_height) = active.board_size_transformed();

  // Origin are both set to absolute machine coordinates.
  // Dataset A = The expected places to find the fiducials.
  let mut dataset_a: Vec<Vector2<f32>> = Vec::new();
  // Dataset B = The actual places we find the fiducials.
  let mut dataset_b: Vec<Vector2<f32>> = Vec::new();

  // The matrix default applied to points on the PCB.
  // This is not applied to dataset A
  // because the detection algorithm will apply using Math ✨
  // This is so the camera can find the fiducials
  let pcb_def_matrix = if active.rotate_90 {
    nalgebra::Matrix3::new_rotation(90f32.to_radians())
      .append_translation(&Vector2::new(pcb_width, 0.0))
  } else {
    nalgebra::Matrix3::identity()
  };

  let mut capture_args = crate::camera::CaptureArgs {
    brightness_prec: Some(0.2),
    flash_inner: Some(false),
    flash_middle: Some(true),
    flash_outer: Some(false),
  };

  for fiducial in &active.program.fiducials {
    use nalgebra::{Point2, Vector2};
    dataset_a.push(Vector2::new(fiducial.x, fiducial.y));

    // Push the point to dataset. Let the matrix transform worry about the rotation that we know of.
    let trans_fid = pcb_def_matrix.transform_point(&Point2::new(fiducial.x, fiducial.y));

    println!("{fiducial:?} -> {trans_fid:?}");

    // Add to dataset A what we expect

    let (x, y) = Position::OnPcb {
      pcb_width,
      pcb_height,
      x: trans_fid.x,
      y: trans_fid.y,
    }
    .into_xy()?;

    move_wait(
      HeadMoveTo {
        x,
        y,
        align: crate::head::Align::CamRight,
        ..Default::default()
      }
      .with_speed_prec(active.speed_prec),
    )
    .await?;

    if fiducial.inverted.is_some_and(|v| v) {
      capture_args.brightness_prec = Some(0.4)
    } else {
      capture_args.brightness_prec = Some(0.2)
    }

    let mut image = crate::camera::capture(crate::CameraSide::Right, &capture_args).await?;

    if fiducial.inverted.is_some_and(|v| v) {
      imageproc::image::imageops::invert(&mut image);
    }

    let image_size = image.width() as f32;

    let Some(on_image_xy) = find_fiducial(&image.clone().into()) else {
      format_aplog!("Failed to find fiducial again after matrix")
        .with_image(image.clone())
        .with_step(ActiveProgramNext::DetectMatrix)
        .publish();

      return Err(PnpError::FailedFiducialDetection { x, y });
    };

    // Do not turn Y around!
    // This is not absolute Y but Y on PCB!
    // Which has the same origin as the image.
    let center_y = px_to_mm(on_image_xy.y - image_size / 2.0, crate::CameraSide::Right);
    let center_x = px_to_mm(on_image_xy.x - image_size / 2.0, crate::CameraSide::Right);

    format_aplog!("Fiducial found at {center_x} {center_y}")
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

    // XY Where origin is machine origin
    let fiducial_xy = Vector2::new(trans_fid.x + center_x, trans_fid.y + center_y);
    let fiducial_xy = Vector2::new(trans_fid.x + center_x, trans_fid.y + center_y);

    // Found fiducial, add to dataset B
    dataset_b.push(fiducial_xy);
  }

  // Hopefully by this point the matrix should have the .rotate_90 applied to it automatically.
  let matrix = crate::vision::get_matrix(&dataset_a, &dataset_b);

  // Check with the matrix the first fiducial again
  for fiducial_info in &active.program.fiducials[0..2] {
    let fiducial = nalgebra::Point2::new(fiducial_info.x, fiducial_info.y);
    let fiducial = matrix.transform_point(&fiducial);

    let (x, y) = Position::OnPcb {
      pcb_width,
      pcb_height,
      x: fiducial.x,
      y: fiducial.y,
    }
    .into_xy()?;

    move_wait(
      HeadMoveTo {
        x,
        y,
        align: crate::head::Align::CamRight,
        ..Default::default()
      }
      .with_speed_prec(active.speed_prec),
    )
    .await?;

    if fiducial_info.inverted.is_some_and(|v| v) {
      capture_args.brightness_prec = Some(0.4)
    } else {
      capture_args.brightness_prec = Some(0.2)
    }

    let mut image = crate::camera::capture(crate::CameraSide::Right, &capture_args).await?;

    if fiducial_info.inverted.is_some_and(|v| v) {
      imageproc::image::imageops::invert(&mut image);
    }

    let image_size = image.width() as f32;
    let on_image_xy = find_fiducial(&image.clone().into());

    let Some(on_image_xy) = on_image_xy else {
      format_aplog!("Failed to find fiducial again after matrix")
        .with_image(image.clone())
        .with_step(ActiveProgramNext::DetectMatrix)
        .publish();

      return Err(PnpError::FailedFiducialDetection { x, y });
    };

    let center_x = px_to_mm(on_image_xy.x - image_size / 2.0, crate::CameraSide::Right);
    let center_y = px_to_mm(on_image_xy.y - image_size / 2.0, crate::CameraSide::Right);

    // We failed to find fedicial in the center of the image.
    if center_x.abs() > 1.0 || center_y.abs() > 1.0 {
      format_aplog!("Fiducial accuracy outside tolerance: ({center_x:.2}, {center_y:.2}) > 1.0mm")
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
      return Err(PnpError::FailedFiducialDetection {
        x: fiducial.x,
        y: fiducial.y,
      });
    } else {
      format_aplog!("Fiducial accuracy check: ({center_x:.2}, {center_y:.2})")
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
  }

  active.matrix_pcb = Some(matrix);

  Ok(())
}

#[test]
fn test_rotateion() {
  use imageproc::drawing::*;
  use nalgebra::*;

  let board_width: u32 = 100;
  let board_height: u32 = 50;
  let board_points: Vec<Point2<f32>> = vec![
    Point2::new(5.0, 30.0),
    Point2::new(80.0, 3.0),
    Point2::new(45.0, 8.0),
    Point2::new(88.0, 40.0),
  ];

  let mut canvas = image::RgbaImage::new(board_width + 100, board_height * 2 + 100);

  draw_filled_rect_mut(
    &mut canvas,
    imageproc::rect::Rect::at(50, 50).of_size(board_width, board_height),
    Rgba([0xaa, 0xbb, 0xaa, 255]),
  );

  for point in &board_points {
    draw_filled_circle_mut(
      &mut canvas,
      (point.x as i32 + 50, point.y as i32 + 50),
      2,
      Rgba([0, 255, 0, 255]),
    );
  }

  canvas.save("board.png").unwrap();

  let mut canvas = image::RgbaImage::new(board_width + 100, board_height * 2 + 100);
  draw_filled_rect_mut(
    &mut canvas,
    imageproc::rect::Rect::at(50, 50).of_size(board_height, board_width),
    Rgba([0xbb, 0xaa, 0xaa, 255]),
  );

  let matrix = Matrix3::new_rotation(90f32.to_radians())
    .append_translation(&Vector2::new(board_height as f32, 0.0));

  for point in &board_points {
    let rotated = matrix.transform_point(&Point2::new(point.x, point.y));
    println!("point: {point:?} -> rotated: {rotated:?}");
    draw_filled_circle_mut(
      &mut canvas,
      (rotated.x as i32 + 50, rotated.y as i32 + 50),
      2,
      Rgba([0, 255, 0, 255]),
    );
  }

  canvas.save("board_rotated.png").unwrap();
}
