use crate::router::{
  database::{self, DatabaseEntryDb},
  feeder, head,
  nozzle::{self, NozzleMoveTo},
  position::Position,
};

#[derive(Debug, Clone, serde::Deserialize, serde::Serialize)]
#[qubit::ts]
pub enum PickUpFrom {
  Feeder {
    feeder_id: u8,

    /// The `FeederParams` to use when picking up
    params_id: Option<uuid::Uuid>,
  },
  Place {
    x: f32,
    y: f32,
    z: Option<i16>,
    rotation: Option<f32>,
  },
}

impl PickUpFrom {
  fn coords(&self) -> crate::Result<(f32, f32, i16, f32)> {
    let def_z = NozzleMoveTo::DOWN_POS;
    match *self {
      PickUpFrom::Feeder {
        feeder_id,
        params_id: None,
      } => {
        let (x, y) = Position::Feeder(feeder_id).into_xy()?;

        Ok((x, y, def_z, 0.0))
      }

      PickUpFrom::Feeder {
        feeder_id,
        params_id: Some(params_id),
      } => {
        let params = database::feeder_params::FeederParams::db_get(&params_id)?;
        let (x, y) = Position::Feeder(feeder_id).into_xy()?;

        Ok((
          x + params.offset_x.unwrap_or(0.0),
          y + params.offset_y.unwrap_or(0.0),
          def_z + params.offset_z.unwrap_or(0),
          params.pickup_rotation.unwrap_or(0.0),
        ))
      }

      PickUpFrom::Place { x, y, z, rotation } => {
        Ok((x, y, z.unwrap_or(def_z), rotation.unwrap_or(0.0)))
      }
    }
  }
}

#[derive(Debug, Clone, serde::Deserialize, serde::Serialize)]
#[qubit::ts(rename_all = "camelCase")]
pub struct Pickup {
  pub nozzle_id: u8,

  #[serde(flatten)]
  pub from: PickUpFrom,
}

pub async fn pickup(args: &Pickup) -> crate::Result<()> {
  let nzid = args.nozzle_id;
  let (x, y, z, rotation) = args.from.coords()?;

  head::move_and_wait(head::HeadMoveTo::new(x, y, head::Align::Nozzle(nzid))).await?;

  if let PickUpFrom::Feeder { feeder_id, .. } = args.from {
    feeder::feeder_action(feeder_id, feeder::FeederAction::Open).await?;
  }

  nozzle::rotate(&nozzle::NozzleRotate::new(nzid, rotation)).await?;
  nozzle::move_to_wait(&nozzle::NozzleMoveTo::to(nzid, z)).await?;
  nozzle::action(nzid, &nozzle::NozzleAction::SuckStart).await?;
  nozzle::move_to_wait(&nozzle::NozzleMoveTo::up(nzid)).await?;

  if let PickUpFrom::Feeder { feeder_id, .. } = args.from {
    feeder::feeder_action(feeder_id, feeder::FeederAction::Close).await?;
  }

  Ok(())
}
