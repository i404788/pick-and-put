use crate::{
  CameraSide,
  camera::{CaptureArgs, capture_nozzle},
  format_aplog, px_to_mm,
};

use imageproc::image::{DynamicImage, GrayImage, Rgba};
use pick_and_put_lib::computer_vision::find_bounding_rect;

pub struct NozzleScanResult {
  pub width: f32,
  pub height: f32,
  pub offset_x: f32,
  pub offset_y: f32,
  pub angle_degrees: f32,
  pub image: DynamicImage,
  pub rect: imageproc::rect::Rect,
}

impl NozzleScanResult {
  // pub fn identity() -> Self {
  //   NozzleScanResult {
  //     width: 0.0,
  //     height: 0.0,
  //     offset_x: 0.0,
  //     offset_y: 0.0,
  //     angle_degrees: 0.0,
  //   }
  // }

  pub fn offset_point(&self, point: nalgebra::Point2<f32>) -> nalgebra::Point2<f32> {
    point + nalgebra::Vector2::new(-self.offset_x, self.offset_y)
  }
}

pub async fn nozzle_scan(
  nozzle_id: u8,
  side: CameraSide,
  args: CaptureArgs,
) -> crate::Result<Option<NozzleScanResult>> {
  let image: GrayImage = capture_nozzle(nozzle_id, side, args).await?.try_into()?;
  let img_width = image.width() as f32;
  let img_height = image.height() as f32;
  let dyn_image: DynamicImage = image.clone().into();

  if let Some(rect) = find_bounding_rect(&image.clone().into()) {
    let center_comp = rect.center();
    let angle_degrees = rect.rotation();
    let offset_x = px_to_mm(center_comp.x - img_width / 2.0, side);
    let offset_y = px_to_mm(center_comp.y - img_height / 2.0, side);

    format_aplog!("Scanned nozzle {nozzle_id} on {side:?}\nwith component ({offset_x}, {offset_y} {angle_degrees}°)")
      .with_image_marked(dyn_image, format!("{} degrees", rect.rotation()))
      .with_drawn(|img| {
        use imageproc::drawing::*;
        draw_hollow_polygon_mut(img, &rect.polygon(), Rgba([255, 0, 0, 255]));
      })
      .publish();

    Ok(Some(NozzleScanResult {
      rect,
      image: dyn_image,

      width: rect.width(),
      height: rect.height(),
      angle_degrees,
      offset_x,
      offset_y,
    }))
  } else {
    format_aplog!("Scanned nozzle {nozzle_id} on {side:?} no component")
      .with_image_marked(dyn_image, "empty")
      .publish();

    Ok(None)
  }
}
