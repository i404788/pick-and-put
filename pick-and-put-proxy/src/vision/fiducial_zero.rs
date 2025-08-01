use std::sync::LazyLock;

use imageproc::image::{
  GrayImage,
  imageops::{FilterType, resize},
  load_from_memory,
};

use crate::vision::CenteredPxPoint;

// The smaller the image the faster the find.
static RESIZE: u32 = 3;
static TEMPLATE: LazyLock<GrayImage> = LazyLock::new(|| {
  let bytes = include_bytes!("./fiducial_zero.png");
  let image = load_from_memory(bytes).unwrap();
  let resized = image.resize(
    image.width() / RESIZE,
    image.height() / RESIZE,
    FilterType::Nearest,
  );

  resized.into()
});

const VALUE_CUTOFF: f32 = 52342120.0;

/// Find the fiducial zero in the image.
/// Returns the center of the fiducial if found, otherwise None.
///
pub fn find_fiducial_zero(image: GrayImage) -> crate::Result<Option<CenteredPxPoint>> {
  use imageproc::template_matching::{MatchTemplateMethod, find_extremes};
  let resized = resize(
    &image,
    image.width() / RESIZE,
    image.height() / RESIZE,
    FilterType::Nearest,
  );

  let output = imageproc::template_matching::match_template_parallel(
    &resized,
    &TEMPLATE,
    MatchTemplateMethod::SumOfSquaredErrors,
  );

  let extremes = find_extremes(&output);
  if extremes.min_value > VALUE_CUTOFF {
    return Ok(None);
  }

  let x = (extremes.min_value_location.0) + TEMPLATE.width() / 2;
  let y = (extremes.min_value_location.1) + TEMPLATE.height() / 2;

  Ok(Some(CenteredPxPoint::from_topleft(
    (x * RESIZE) as f32,
    (y * RESIZE) as f32,
    image.width() as f32,
    image.height() as f32,
    crate::CameraSide::Left,
  )))
}
