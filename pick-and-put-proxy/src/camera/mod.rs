mod camera_routes;
mod capture_args;
mod capture_big;
mod capture_nozzles;
mod px_conversion;
mod side_aware_flip;

pub use camera_routes::router;
use image::GrayImage;
use tokio::sync::OnceCell;

use crate::ensure;

pub use capture_args::*;
pub use capture_big::capture_big;
pub use capture_nozzles::*;
pub use px_conversion::*;

use protocol::neoden_k1830::camera::*;

static FRONT: tokio::sync::OnceCell<tokio::sync::Mutex<CameraMan>> = OnceCell::const_new();
static BACK: tokio::sync::OnceCell<tokio::sync::Mutex<CameraMan>> = OnceCell::const_new();
static RIGHT: tokio::sync::OnceCell<tokio::sync::Mutex<CameraMan>> = OnceCell::const_new();
static LEFT: tokio::sync::OnceCell<tokio::sync::Mutex<CameraMan>> = OnceCell::const_new();

pub async fn get_cameraman(side: CameraSide) -> &'static tokio::sync::Mutex<CameraMan> {
  match side {
    CameraSide::Front => &FRONT,
    CameraSide::Right => &RIGHT,
    CameraSide::Left => &LEFT,
    CameraSide::Back => &BACK,
  }
  .get_or_init(async || tokio::sync::Mutex::new(CameraMan::new(side.into()).await))
  .await
}

#[cfg(feature = "simulate")]
pub async fn capture(side: CameraSide, _args: &CaptureArgs) -> crate::Result<GrayImage> {
  let image = match side {
    CameraSide::Front | CameraSide::Back => GrayImage::new(480, 480),
    CameraSide::Right | CameraSide::Left => GrayImage::new(960, 960),
  };

  Ok(image)
}

#[cfg(not(feature = "simulate"))]
pub async fn capture(side: CameraSide, args: &CaptureArgs) -> crate::Result<GrayImage> {
  let cameraman = get_cameraman(side).await;
  let camera = cameraman.lock().await;
  ensure!(
    ARG,
    args.brightness().abs() <= 1.0,
    "Brightness must be between 0 and 1"
  );

  let image = {
    camera.toggle_ready().await;
    camera
      .capture(
        args.brightness().abs(),
        args.flash_outer.unwrap_or(false),
        args.flash_middle.unwrap_or(true),
        args.flash_inner.unwrap_or(true),
        args.force_size,
      )
      .await?
  };

  let size = image.1 as u32;
  let mut gray_image = GrayImage::from_vec(size, size, image.0).ok_or(
    crate::PnpError::ImageConversion("Could not deserialize image".to_string()),
  )?;

  side_aware_flip::side_aware_flip(side, &mut gray_image);

  Ok(gray_image)
}
