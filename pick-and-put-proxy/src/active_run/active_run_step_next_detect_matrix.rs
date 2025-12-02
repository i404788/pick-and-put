use image::Rgba;
use pick_and_put_lib::computer_vision::find_fiducial;

use crate::{PnpError, format_rlog, head::move_wait, position::Position, px_to_mm};

use super::ActiveRunNext;

const FID_BRIGHTNESS: f32 = 0.14;
const INV_FID_BRIGHTNESS: f32 = 0.4;

pub async fn step_detect_matrix(active: &mut super::ActiveRun) -> crate::Result<()> {
  use crate::head::HeadMoveTo;
  use nalgebra::Vector2;

  let (pcb_width, pcb_height) = active.board_size_transformed();

  // Origin are both set to absolute machine coordinates.
  // Dataset A = The expected places to find the fiducials.
  let mut dataset_a: Vec<Vector2<f64>> = Vec::new();
  // Dataset B = The actual places we find the fiducials.
  let mut dataset_b: Vec<Vector2<f64>> = Vec::new();

  // The matrix default applied to points on the PCB.
  // This is not applied to dataset A
  // because the detection algorithm will apply using Math ✨
  // This is so the camera can find the fiducials
  let pcb_def_matrix = if active.rotate_90 {
    nalgebra::Matrix3::new_rotation(90f64.to_radians())
      .append_translation(&Vector2::new(pcb_width as f64, 0.0))
  } else {
    nalgebra::Matrix3::identity()
  };

  let mut capture_args = crate::camera::CaptureArgs {
    brightness_prec: Some(FID_BRIGHTNESS),
    flash_inner: Some(false),
    flash_middle: Some(true),
    flash_outer: Some(false),
    force_size: None,
    z_offset: None,
  };

  for fiducial in &active.program.fiducials {
    use nalgebra::{Point2, Vector2};
    dataset_a.push(Vector2::new(fiducial.x as f64, fiducial.y as f64));

    // Push the point to dataset. Let the matrix transform worry about the rotation that we know of.
    let trans_fid =
      pcb_def_matrix.transform_point(&Point2::new(fiducial.x.into(), fiducial.y.into()));

    println!("{fiducial:?} -> {trans_fid:?}");

    // Add to dataset A what we expect

    let (x, y) = Position::OnPcb {
      pcb_width,
      pcb_height,
      x: trans_fid.x,
      y: trans_fid.y,
    }
    .into_xy()?;

    crate::head::move_wait(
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
      capture_args.brightness_prec = Some(INV_FID_BRIGHTNESS)
    } else {
      capture_args.brightness_prec = Some(FID_BRIGHTNESS)
    }

    if fiducial.outer_flash {
      capture_args.flash_outer = Some(true);
      capture_args.flash_middle = Some(true);
    } else {
      capture_args.flash_outer = Some(false);
      capture_args.flash_middle = Some(true);
    }

    let mut image = crate::camera::capture(crate::CameraSide::Right, &capture_args).await?;

    if fiducial.inverted.is_some_and(|v| v) {
      imageproc::image::imageops::invert(&mut image);
    }

    let image_size = image.width() as f64;

    let Some(on_image_xy) = find_fiducial(image.clone()) else {
      format_rlog!("Failed to find fiducial again after matrix")
        .with_image(image.clone())
        .with_step(ActiveRunNext::DetectMatrix)
        .publish();

      return Err(PnpError::FailedFiducialDetection { x, y });
    };

    // Do not turn Y around!
    // This is not absolute Y but Y on PCB!
    // Which has the same origin as the image.
    let center_y = px_to_mm(on_image_xy.y - image_size / 2.0, crate::CameraSide::Right);
    let center_x = px_to_mm(on_image_xy.x - image_size / 2.0, crate::CameraSide::Right);

    format_rlog!("Fiducial found at {center_x} {center_y}")
      .with_image(image.clone())
      .with_step(ActiveRunNext::DetectMatrix)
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

    // Found fiducial, add to dataset B
    dataset_b.push(fiducial_xy);
  }

  // Hopefully by this point the matrix should have the .rotate_90 applied to it automatically.
  let matrix = crate::vision::get_matrix(&dataset_a, &dataset_b);

  // Check with the matrix the first fiducial again
  for fiducial_info in &active.program.fiducials[0..2] {
    let fiducial = nalgebra::Point2::new(fiducial_info.x as f64, fiducial_info.y as f64);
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
      capture_args.brightness_prec = Some(INV_FID_BRIGHTNESS)
    } else {
      capture_args.brightness_prec = Some(FID_BRIGHTNESS)
    }

    if fiducial_info.outer_flash {
      capture_args.flash_outer = Some(true);
      capture_args.flash_middle = Some(true);
    } else {
      capture_args.flash_outer = Some(false);
      capture_args.flash_middle = Some(true);
    }

    let mut image = crate::camera::capture(crate::CameraSide::Right, &capture_args).await?;

    if fiducial_info.inverted.is_some_and(|v| v) {
      imageproc::image::imageops::invert(&mut image);
    }

    let image_size = image.width() as f64;
    let on_image_xy = find_fiducial(image.clone());

    let Some(on_image_xy) = on_image_xy else {
      format_rlog!("Failed to find fiducial again after matrix")
        .with_image(image.clone())
        .with_step(ActiveRunNext::DetectMatrix)
        .publish();

      return Err(PnpError::FailedFiducialDetection { x, y });
    };

    let center_x = px_to_mm(on_image_xy.x - image_size / 2.0, crate::CameraSide::Right);
    let center_y = px_to_mm(on_image_xy.y - image_size / 2.0, crate::CameraSide::Right);

    // We failed to find fedicial in the center of the image.
    if center_x.abs() > 0.5 || center_y.abs() > 0.5 {
      format_rlog!("Fiducial accuracy outside tolerance: ({center_x:.2}, {center_y:.2}) > 0.5mm")
        .with_image(image.clone())
        .with_step(ActiveRunNext::DetectMatrix)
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
      format_rlog!("Fiducial accuracy check: ({center_x:.2}, {center_y:.2})")
        .with_image(image.clone())
        .with_step(ActiveRunNext::DetectMatrix)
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
