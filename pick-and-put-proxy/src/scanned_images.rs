use futures::Stream;
use imageproc::drawing::draw_text_mut;

use crate::{
  Notifier,
  database::{DatabaseEntryDb, ImageEntry},
};

static SCANNED_IMAGE: Notifier<ImageEntry> = Notifier::new();

pub fn publish_scanned(mut image: image::DynamicImage, mark: &str) {
  tokio::spawn(async move {
    draw_text_mut(
      &mut image,
      Rgba([255, 0, 0, 255]),
      10,
      10,
      Scale::uniform(20.0),
      &font,
      mark,
    );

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
