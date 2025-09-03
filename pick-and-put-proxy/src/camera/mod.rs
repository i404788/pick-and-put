mod camera_routes;
mod capture_args;
mod capture_nozzles;
mod px_conversion;

pub use camera_routes::router;
use image::GrayImage;

use std::sync::OnceLock;

use crate::ensure;

pub use capture_args::*;
pub use capture_nozzles::*;
pub use px_conversion::*;

use protocol::neoden_k1830::camera::*;

static FRONT: OnceLock<CameraMan> = OnceLock::new();
static BACK: OnceLock<CameraMan> = OnceLock::new();
static RIGHT: OnceLock<CameraMan> = OnceLock::new();
static LEFT: OnceLock<CameraMan> = OnceLock::new();

/// Flip the image so that it aligns with the same
/// perspective as the user standing in front
///
/// So topleft is x 0 and y 512 (same as head)
fn side_aware_flip(side: CameraSide, image: &mut image::GrayImage) {
  match side {
    CameraSide::Left | CameraSide::Right => {
      image::imageops::flip_horizontal_in_place(image);
      image::imageops::flip_vertical_in_place(image);
    }
    CameraSide::Back => {
      image::imageops::flip_vertical_in_place(image);
    }
    CameraSide::Front => {
      image::imageops::flip_horizontal_in_place(image);
    }
  }
}

pub async fn capture(side: CameraSide, args: &CaptureArgs) -> crate::Result<GrayImage> {
  let lock = match side {
    CameraSide::Front => &FRONT,
    CameraSide::Back => &BACK,
    CameraSide::Right => &RIGHT,
    CameraSide::Left => &LEFT,
  };

  let camera = match lock.get() {
    Some(c) => c,
    None => {
      let instance = CameraMan::new(match side {
        CameraSide::Front => Camera::Front,
        CameraSide::Back => Camera::Back,
        CameraSide::Right => Camera::Right,
        CameraSide::Left => Camera::Left,
      })
      .await;

      lock.set(instance).ok();
      lock.get().unwrap()
    }
  };

  ensure!(
    ARG,
    args.brightness().abs() <= 1.0,
    "Brightness must be between 0 and 1"
  );

  let image = camera
    .capture(
      args.brightness().abs(),
      args.flash_outer.unwrap_or(true),
      args.flash_middle.unwrap_or(true),
      args.flash_inner.unwrap_or(true),
    )
    .await?;

  let size = image.1 as u32;
  let mut gray_image = GrayImage::from_vec(size, size, image.0).ok_or(
    crate::PnpError::ImageConversion("Could not deserialize image".to_string()),
  )?;

  side_aware_flip(side, &mut gray_image);
  Ok(gray_image)
}
