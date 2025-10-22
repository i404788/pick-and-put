use std::collections::BTreeMap;

use facet::Facet;
use feox_db::{DatabaseModel, Table};

use ulid::Ulid;

use crate::{
  RouteCtx,
  feeder::FeederAction,
  math::{TransformXYZC, Vec3},
};

#[derive(Debug, Clone, serde::Deserialize, serde::Serialize, Facet, PartialEq, PartialOrd)]
#[qubit::ts]
#[repr(C)]
pub enum Behaviour {
  Tray(#[ts(as = "String")] ulid::Ulid),
  FeederMan(u8),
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
      behaviour: Behaviour::FeederMan(name),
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
    Behaviour::Tray(_) => todo!("Trays need to be implemented"),
    Behaviour::FeederMan(id) => {
      let mut feederman = crate::feeder::get_feederman().await.lock().await;

      match action {
        FeederAction::Open => feederman.open_one(id as usize).await?,
        FeederAction::Close => feederman.close_one(id as usize).await?,
      };
    }
    Behaviour::NoAction => {}
  };

  Ok(())
}

crate::make_feox_db_routes!(
  Feeder,
  Ulid,
  get_feeders,
  attach_component,
  detach_component,
  actuate
);
