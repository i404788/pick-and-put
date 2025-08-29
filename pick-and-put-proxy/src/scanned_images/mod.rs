use std::sync::LazyLock;

use futures::Stream;
use image::{DynamicImage, Rgb};
use imageproc::drawing::draw_text;

use ab_glyph::{FontRef, PxScale};

use crate::{
  Notifier,
  database::{DatabaseEntryDb, ImageEntry},
};

static SCANNED_IMAGE: Notifier<ImageEntry> = Notifier::new();

static FONT: LazyLock<FontRef> = LazyLock::new(|| {
  FontRef::try_from_slice(include_bytes!("DejaVuSans.ttf")).expect("Failed to load font")
});

fn mark_image(image: DynamicImage, mark: &str) -> DynamicImage {
  let height = 12.4;
  let scale = PxScale {
    x: height * 2.0,
    y: height,
  };

  draw_text(
    &image.to_rgb8(),
    Rgb([0u8, 0u8, 255u8]),
    8,
    6,
    scale,
    &*FONT,
    mark,
  )
  .into()
}

pub fn publish_scanned(image: image::DynamicImage, mark: String) {
  tokio::spawn(async move {
    let image = mark_image(image, &mark);
    let image = ImageEntry::from(image);

    if let Err(e) = image.db_put() {
      log::error!("Could not save image {e}");
      return;
    };

    SCANNED_IMAGE.send(&image).await;
  });
}

#[qubit_macros::handler(subscription)]
pub async fn subScanImages(_ctx: crate::RouteCtx) -> impl Stream<Item = ImageEntry> {
  SCANNED_IMAGE.subscribe().await
}
