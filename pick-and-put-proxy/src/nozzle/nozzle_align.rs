use crate::{
  CameraSide,
  camera::{CaptureArgs, capture_nozzle},
  format_aplog, px_to_mm,
};

use super::{NozzleMemory, NozzleMemoryState, NozzleRotate, rotate};
use imageproc::image::{DynamicImage, GrayImage, Rgba};
use pick_and_put_lib::computer_vision::find_bounding_rect;

#[derive(Default, Debug, Clone, serde::Deserialize, serde::Serialize)]
#[qubit::ts(rename_all = "camelCase")]
pub struct NozzleScanResult {
  pub offset_x: f32,
  pub offset_y: f32,
  pub angle_degrees: f32,
}

impl NozzleScanResult {
  pub fn identity() -> Self {
    NozzleScanResult {
      offset_x: 0.0,
      offset_y: 0.0,
      angle_degrees: 0.0,
    }
  }

  pub fn offset_point(&self, point: nalgebra::Point2<f32>) -> nalgebra::Point2<f32> {
    point + nalgebra::Vector2::new(self.offset_x, self.offset_y)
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
      offset_x,
      offset_y,
      angle_degrees,
    }))
  } else {
    format_aplog!("Scanned nozzle {nozzle_id} on {side:?} no component")
      .with_image_marked(dyn_image, "empty")
      .publish();

    Ok(None)
  }
}

pub async fn nozzle_align(nozzle_id: u8, side: CameraSide, args: CaptureArgs) -> crate::Result<()> {
  let image: GrayImage = capture_nozzle(nozzle_id, side, args).await?.try_into()?;
  let img_width = image.width() as f32;
  let img_height = image.height() as f32;

  if let Some(rect) = find_bounding_rect(&image.into()) {
    let angle = rect.rotation();
    let center_comp = rect.center();
    let offset_x = px_to_mm(center_comp.x - img_width / 2.0, side);
    let offset_y = px_to_mm(center_comp.y - img_height / 2.0, side);

    rotate(&NozzleRotate {
      id: nozzle_id,
      degrees: -angle,
      ..Default::default()
    })
    .await
    .unwrap();

    dbg!(offset_x, offset_y, angle,);

    NozzleMemory::get_mut(nozzle_id).await.state = NozzleMemoryState::Component {
      offset_x,
      offset_y,
      angle,
    };
  } else {
    // TODO: Maybe nozzle is not sucking?
    NozzleMemory::get_mut(nozzle_id).await.state = NozzleMemoryState::SuckingEmpty;
    log::warn!("No component found for nozzle {nozzle_id} on {side:?}");
  }

  Ok(())
}
