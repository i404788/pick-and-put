use crate::{
  CameraSide,
  camera::{CaptureArgs, capture_nozzle},
  px_to_mm,
};

use super::{NozzleMemory, NozzleMemoryState, NozzleRotate, rotate};
use imageproc::{
  drawing::draw_hollow_polygon_mut,
  image::{DynamicImage, GrayImage, Rgba},
};
use pick_and_put_lib::computer_vision::find_bounding_rect;

pub async fn nozzle_scan(
  nozzle_id: u8,
  side: CameraSide,
  args: CaptureArgs,
) -> crate::Result<Option<nalgebra::Matrix3<f32>>> {
  let image: GrayImage = capture_nozzle(nozzle_id, side, args).await?.try_into()?;
  let img_width = image.width() as f32;
  let img_height = image.height() as f32;

  if let Some(rect) = find_bounding_rect(&image.clone().into()) {
    dbg!(&rect);

    let mut img: DynamicImage = image.clone().into();
    draw_hollow_polygon_mut(&mut img, &rect.polygon(), Rgba([255, 0, 0, 255]));
    img.save(format!("./image-{nozzle_id}.png")).unwrap();
    println!("Saved image for nozzle {nozzle_id} with bounding rect");

    let angle = rect.rotation();
    let center_comp = rect.center();
    let offset_x = px_to_mm(center_comp.x - img_width / 2.0, side);
    let offset_y = px_to_mm(center_comp.y - img_height / 2.0, side);

    use nalgebra::{Matrix3, vector};

    let mut marix = Matrix3::new_rotation(angle.to_radians());
    marix.append_translation_mut(&vector![offset_x, offset_y]);

    Ok(Some(marix))
  } else {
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
