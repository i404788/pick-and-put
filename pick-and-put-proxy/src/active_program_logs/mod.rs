mod draw_text;

use image::{DynamicImage, GenericImage, GenericImageView};

use crate::{
  SubscribableValue,
  active_program::ActiveProgramNext,
  database::{DatabaseEntryDb, ImageEntry},
  quick_crosshair, quick_crosshair_mut,
};

use futures::Stream;

static ACTIVE_PROGRAM_LOGS: SubscribableValue<Vec<APLog>> = SubscribableValue::new(Vec::new());

/// Active Program Log (aka. APLog) cam be used to message the frontend about
/// progression in an active program.
#[qubit::ts]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct APLog {
  pub id: uuid::Uuid,
  pub image: Option<uuid::Uuid>,
  pub step: Option<ActiveProgramNext>,
  pub message: String,
}

impl APLog {
  pub fn new(message: impl Into<String>) -> Self {
    Self {
      id: uuid::Uuid::new_v4(),
      image: None,
      step: None,
      message: message.into(),
    }
  }

  pub fn with_image(mut self, image: impl Into<ImageEntry>) -> Self {
    let entry: ImageEntry = image.into();
    self.image = Some(entry.id);
    self
  }

  pub fn with_crosshair(self) -> Self {
    self.with_drawn(|img| {
      let (width, height) = img.dimensions();
      // Draw crosshair
      for x in 0..width {
        img.put_pixel(x, height / 2, image::Rgba([255, 0, 0, 255]));
      }
      for y in 0..height {
        img.put_pixel(width / 2, y, image::Rgba([255, 0, 0, 255]));
      }
    })
  }

  pub fn with_image_marked(self, image: impl Into<ImageEntry>, message: impl Into<String>) -> Self {
    self.with_image(image).with_drawn(|img| {
      draw_text::draw_text(img, &message.into());
    })
  }

  pub fn with_step(mut self, step: ActiveProgramNext) -> Self {
    self.step = Some(step);
    self
  }

  pub fn with_drawn<F>(self, f: F) -> Self
  where
    F: FnOnce(&mut DynamicImage),
  {
    let Some(id) = self.image else {
      return self;
    };

    let mut image = ImageEntry::db_get(&id).unwrap();
    let mut dyn_image = image.get_dynamic_image().unwrap();
    f(&mut dyn_image);

    image.set_dynamic_image(dyn_image);
    image.db_put().expect("Unsaved");

    self
  }

  pub fn publish(self) {
    log::info!("Publishing APLog: {}", self.message);
    tokio::spawn(async move { ACTIVE_PROGRAM_LOGS.modify(|f| f.insert(0, self)).await });
  }
}

#[macro_export]
macro_rules! format_aplog {
    ($($arg:tt)*) => {
        $crate::APLog::new(format!($($arg)*))
    }
}

#[qubit::handler(query, name = "getActiveProgramLogs")]
pub async fn get_active_program_logs(_ctx: crate::RouteCtx) -> Vec<APLog> {
  ACTIVE_PROGRAM_LOGS.cloned().await
}

#[qubit::handler(subscription, name = "subActiveProgramLogs")]
pub async fn sub_active_program_logs(_ctx: crate::RouteCtx) -> impl Stream<Item = Vec<APLog>> {
  ACTIVE_PROGRAM_LOGS.subscribe().await
}
