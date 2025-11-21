use std::collections::{BTreeMap, BTreeSet};

use facet::Facet;
use feox_db::{DatabaseModel, Table};

use image::GrayImage;
use ulid::Ulid;

use crate::{
  RouteCtx,
  camera::mm_to_px,
  feeder::FeederAction,
  math::{TransformXYZC, Vec3},
};

#[derive(Debug, Clone, serde::Deserialize, serde::Serialize, Facet, PartialEq, PartialOrd)]
#[serde(tag = "kind")]
#[qubit::ts]
#[repr(C)]
pub enum Behaviour {
  Tray {
    #[ts(as = "String")]
    tray_id: ulid::Ulid,
    /// Which slot index are filled and can be picked
    /// This should be populated by `scanFeederTray`
    filled_slots: BTreeSet<usize>,
  },
  FeederMan {
    /// Id set in Feeder Manager
    id: u8,
  },
  NoAction,
}

#[derive(Debug, Clone, serde::Deserialize, serde::Serialize, Facet, PartialEq, PartialOrd)]
#[serde(rename_all = "camelCase")]
#[qubit::ts(optional_fields)]
pub struct Feeder {
  #[ts(as = "String")]
  pub id: ulid::Ulid,
  pub name: String,
  pub namespace: String,

  pub origin: TransformXYZC,
  pub behaviour: Behaviour,

  /// FootprintId/Value
  #[ts(as = "Option<(String, String)>")]
  pub attached: Option<(ulid::Ulid, String)>,
}

impl Feeder {
  /// Construct new feeder using the built-in feederman behaviour
  pub fn new_feederman(name: u8, namespace: String, pos: Vec3, z_rad: f32) -> Self {
    Feeder {
      id: ulid::Ulid::new(),
      name: format!("Feeder {name:02}"),
      namespace,
      origin: TransformXYZC {
        position: pos,
        c: z_rad,
      },
      behaviour: Behaviour::FeederMan { id: name },
      attached: None,
    }
  }
}

impl DatabaseModel for Feeder {
  fn partition() -> &'static str {
    "feeder"
  }
}

/// Get all feeders by namespace.name
#[qubit::handler(query, name = "getFeeders")]
async fn get_feeders(_ctx: RouteCtx) -> crate::Result<BTreeMap<String, BTreeMap<String, String>>> {
  let table = Table::<Feeder>::new();

  let mut namespaces = BTreeMap::<String, BTreeMap<String, String>>::new();

  for entry in table.iter() {
    let feeder = entry.unarchived()?;
    let namespace = namespaces.entry(feeder.namespace.clone()).or_default();
    namespace
      .entry(feeder.name.clone())
      .or_insert(feeder.id.to_string());
  }

  Ok(namespaces)
}

#[qubit::handler(mutation, name = "attachComponent")]
async fn attach_component(
  _ctx: RouteCtx,
  feeder_id: String,
  fp_id: String,
  value: Option<String>,
) -> crate::Result<()> {
  let table = Table::<Feeder>::new();
  let feeder_id = Ulid::from_string(&feeder_id)?;
  let fp_id = Ulid::from_string(&fp_id)?;
  let feeder = table.get_one(feeder_id)?;
  let mut feeder = feeder.unarchived()?;

  feeder.attached = Some((fp_id, value.unwrap_or_default()));
  table.set_one(feeder_id, &feeder)?;

  Ok(())
}

#[qubit::handler(mutation, name = "detachComponent")]
async fn detach_component(_ctx: RouteCtx, feeder_id: String) -> crate::Result<()> {
  let table = Table::<Feeder>::new();
  let feeder_id = Ulid::from_string(&feeder_id)?;
  let feeder = table.get_one(feeder_id)?;
  let mut feeder = feeder.unarchived()?;

  feeder.attached = None;
  table.set_one(feeder_id, &feeder)?;

  Ok(())
}

#[qubit::handler(mutation, name = "actuate")]
async fn actuate(_ctx: RouteCtx, feeder_id: String, action: FeederAction) -> crate::Result<()> {
  let table = Table::<Feeder>::new();
  let feeder_id = Ulid::from_string(&feeder_id)?;
  let feeder = table.get_one(feeder_id)?;
  let feeder = feeder.unarchived()?;

  match feeder.behaviour {
    Behaviour::FeederMan { id } => {
      let mut feederman = crate::feeder::get_feederman().await.lock().await;

      match action {
        FeederAction::Open => feederman.open_one(id as usize).await?,
        FeederAction::Close => feederman.close_one(id as usize).await?,
      };
    }
    Behaviour::NoAction => {}
    Behaviour::Tray { .. } => {}
    other => todo!("Other actuate: {other:?}"),
  };

  Ok(())
}

#[qubit::handler(mutation, name = "scanFeederTray")]
pub async fn scan_feeder_tray(_ctx: (), id: String) -> crate::Result<Feeder> {
  let feeder_id = ulid::Ulid::from_string(&id)?;
  let feeder_table = Table::<Feeder>::new();
  let entry = feeder_table.get_one(feeder_id)?;
  let mut feeder = entry.unarchived()?;

  let Behaviour::Tray {
    tray_id,
    ref mut filled_slots,
  } = feeder.behaviour
  else {
    return Err(crate::PnpError::UnexpectedError(format!(
      "Given feeder is not a tray"
    )));
  };

  let table = Table::<super::Tray>::new();
  let entry = table.get_one(tray_id)?;
  let tray = entry.unarchived()?;

  let Some(img_filled_id) = tray.slot_filled_image else {
    return Err(crate::PnpError::UnexpectedError(format!(
      "Missing slot filled image"
    )));
  };

  let Some(img_empty_id) = tray.slot_empty_image else {
    return Err(crate::PnpError::UnexpectedError(format!(
      "Missing slot filled image"
    )));
  };

  let table_images = Table::<super::ImageEntry>::new();
  let img_filled: GrayImage = table_images
    .get_one(img_filled_id)?
    .unarchived()?
    .get_dynamic_image()?
    .into();

  let img_empty: GrayImage = table_images
    .get_one(img_empty_id)?
    .unarchived()?
    .get_dynamic_image()?
    .into();

  let position = feeder.origin.position;
  let width = tray.slot_count_x as f32 * tray.slot_delta_x;
  let height = tray.slot_count_y as f32 * tray.slot_delta_y;

  let mut tray_img = crate::camera::capture_big(
    position.x as f64,
    position.y as f64,
    width as f64,
    height as f64,
    Default::default(),
  )
  .await?;

  let delta_x_px = mm_to_px(tray.slot_delta_x as f64, crate::CameraSide::Left);
  let delta_y_px = mm_to_px(tray.slot_delta_y as f64, crate::CameraSide::Left);

  filled_slots.clear();

  tray_img.save(format!("tray.png")).unwrap();

  use imageproc::template_matching::{
    MatchTemplateMethod::SumOfSquaredErrorsNormalized, find_extremes, match_template_parallel,
  };
  let mut slot: usize = 0;
  for row_y in 0..tray.slot_count_y as usize {
    for row_x in 0..tray.slot_count_x as usize {
      let x = row_x as f64 * delta_x_px;
      let y = row_y as f64 * delta_y_px;

      let slot_img = image::imageops::crop(
        &mut tray_img,
        x as u32,
        y as u32,
        delta_x_px as u32,
        delta_y_px as u32,
      )
      .to_image();

      slot_img.save(format!("slot-{slot:02}.png")).unwrap();

      let filled_result =
        match_template_parallel(&slot_img, &img_filled, SumOfSquaredErrorsNormalized);

      let empty_result =
        match_template_parallel(&slot_img, &img_empty, SumOfSquaredErrorsNormalized);

      // The lower score the better!
      let filled_score = find_extremes(&filled_result).min_value;
      let empty_score = find_extremes(&empty_result).min_value;

      if filled_score > empty_score {
        slot += 1;
        continue;
      }

      filled_slots.insert(slot);
      slot += 1;
    }
  }

  feeder_table.set_one(feeder.id, &feeder)?;

  Ok(feeder)
}

crate::make_feox_db_routes!(
  Feeder,
  Ulid,
  get_feeders,
  attach_component,
  detach_component,
  scan_feeder_tray,
  actuate
);
