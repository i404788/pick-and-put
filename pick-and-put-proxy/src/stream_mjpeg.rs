use std::convert::Infallible;

use axum::{
  body::Body,
  extract::{Path, Query},
};
use futures::{StreamExt, stream};
use image::codecs::jpeg::JpegEncoder;

use crate::camera::{CameraSide, CaptureArgs, capture};

#[derive(serde::Deserialize)]
struct StreamMjpegQuery {}

pub async fn stream_mjpeg(
  Path(side): Path<CameraSide>,
  query: Query<CaptureArgs>,
) -> axum::response::Response {
  let stream = stream::unfold((), move |()| async move {
    let image = capture(side, &query).await.unwrap();

    let mut jpeg = vec![];
    image
      .write_with_encoder(JpegEncoder::new(&mut jpeg))
      .unwrap();

    let mut body: Vec<u8> = vec![];
    body.extend(b"--frame\r\n");
    body.extend(b"Content-type: image/jpeg\r\n");
    body.extend(format!("Content-length: {}\r\n", jpeg.len()).as_bytes());
    body.extend(b"\r\n");
    body.extend(jpeg);

    Some((body, ()))
  })
  .map(|e| -> Result<_, Infallible> { Ok(e) });

  axum::response::Response::builder()
    .header("Content-Type", "multipart/x-mixed-replace; boundary=frame")
    .body(Body::from_stream(stream))
    .unwrap()
}
