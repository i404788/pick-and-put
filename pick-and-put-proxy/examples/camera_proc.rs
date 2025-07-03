use std::fs;

use imageproc::contours::{self, BorderType, Contour};
use imageproc::drawing::{draw_cross_mut, draw_line_segment_mut};
use imageproc::image::{GrayImage, Luma, Pixel, Rgb, Rgba};
use pick_and_put_lib::TagFilteredWs;
use pick_and_put_lib::messages::{AnyMessage, CapturedImage};
use pick_and_put_lib::requests::{CameraCapture, CameraSide, MoveTo, Nozzle};

use imageproc::definitions::HasWhite;

const URI: &str = env!("WEBSOCKET_URI");

#[tokio::main]
pub async fn main() {
  let mut ws = TagFilteredWs::new(32, URI).await.unwrap();
  let orig_x = 300.0;
  let nozzle5 = 9.55;

  let nozzle1 = 94.0;
  let nozzle2 = 73.0;
  let nozzle3 = 52.0;
  let nozzle4 = 31.0;

  let nzid: u8 = 8;

  let offset_nz1 = 94.0;
  let offset_nzx = 21.0;
  let transformed = orig_x + offset_nz1 - offset_nzx * (nzid - 1) as f32;
  assert!(nzid > 0 && nzid <= 8);

  let cmd = MoveTo::xy_wait(transformed, 515.5);
  let msg = ws.send_recv(cmd).await.unwrap();
  println!("At {msg:?}");

  let cmd = Nozzle::Position { id: nzid, pos: 100 };
  ws.send_ignore(cmd).await.unwrap();

  let resp = ws
    .send_recv(CameraCapture {
      side: CameraSide::Back,
      brightness_prec: 0.75,
      flash_inner: true,
      flash_middle: true,
      flash_outer: true,
    })
    .await
    .unwrap();

  let cmd = Nozzle::Position {
    id: nzid,
    pos: 2600,
  };
  ws.send_ignore(cmd).await.unwrap();

  if let AnyMessage::CapturedImage(CapturedImage { width, height, png }) = resp {
    let img = imageproc::image::load_from_memory(&png).unwrap();
    let mut grayimg: GrayImage = img.clone().grayscale().into();
    let mut clrimg = img.to_rgba8();

    use imageproc::contours::find_contours;
    use imageproc::contrast::{ThresholdType, threshold_mut};

    threshold_mut(&mut grayimg, 45, ThresholdType::Binary);

    // let img = threshold(&img.into(), 45, ThresholdType::Binary);
    let countours = find_contours::<u32>(&grayimg);

    for con in countours.iter() {
      if let Some(parent) = con.parent {
        let parent = &countours[parent];
        if parent.border_type != BorderType::Hole {
          continue;
        }

        for point in &parent.points {
          draw_cross_mut(
            &mut clrimg,
            Rgba([255, 30, 30, 255]),
            // Rgba::white(),
            point.x as i32,
            point.y as i32,
          );
        }
      }
    }

    let (w, h) = (width as f32, height as f32);
    draw_line_segment_mut(
      &mut clrimg,
      (w / 2.0, 0.0),
      (w / 2.0, h),
      imageproc::image::Rgba::white(),
    );
    draw_line_segment_mut(
      &mut clrimg,
      (0.0, h / 2.0),
      (w, h / 2.0),
      imageproc::image::Rgba::white(),
    );

    clrimg.save("output.png").unwrap();
  } else {
    println!("Unexpected response: {resp:?}");
  }
}
