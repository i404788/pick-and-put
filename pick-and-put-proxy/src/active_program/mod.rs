mod active_program_routes;
mod active_program_run_contiues;
mod active_program_step_once;
mod active_program_struct;
mod compile_program;
mod program_step;

use std::sync::Mutex;

pub use active_program_step_once::active_program_step_once;
pub use active_program_struct::*;
use imageproc::image::DynamicImage;
pub use program_step::*;
use tokio::task::JoinHandle;

use crate::{
  Notifier, SubscribableValue,
  images::{ImageData, ImageRef},
};
pub use active_program_routes::router;

pub(super) static ACTIVE_PROGRAM: SubscribableValue<Option<ActiveProgram>> =
  SubscribableValue::new(None);

pub(super) static SCANNED_IMAGE: Notifier<ImageRef> = Notifier::new();

// pub fn publish_img(img: DynamicImage) {
//   let image = ImageData::try_from(image)?;
//   let image_ref = crate::images::image_save(image.clone())?;
//   SCANNED_IMAGE.send(ImageRef::new(img));
// }

pub(super) static RUNNING_PROGRAM: Mutex<Option<JoinHandle<()>>> = Mutex::new(None);
