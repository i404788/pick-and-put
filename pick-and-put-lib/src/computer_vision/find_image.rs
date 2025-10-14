use imageproc::{image::GrayImage, point::Point};

const VALUE_CUTOFF: f32 = 52342120.0;

/// Find an image (fiducial) inside another image
pub fn find_image(
  image: impl Into<GrayImage>,
  fiducial: impl Into<GrayImage>,
) -> Option<Point<f32>> {
  use imageproc::template_matching::{MatchTemplateMethod, find_extremes};
  let image = image.into();
  let fiducial = fiducial.into();
  let output = imageproc::template_matching::match_template_parallel(
    &image,
    &fiducial,
    MatchTemplateMethod::SumOfSquaredErrors,
  );

  let extremes = find_extremes(&output);
  eprintln!("{extremes:#?}");
  if extremes.min_value > VALUE_CUTOFF {
    return None;
  }

  let x = (extremes.min_value_location.0) + fiducial.width() / 2;
  let y = (extremes.min_value_location.1) + fiducial.height() / 2;

  Some(Point::new(x as f32, y as f32))
}
