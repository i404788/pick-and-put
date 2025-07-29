use crate::router::{head, nozzle};

#[derive(Debug, Clone, serde::Deserialize, serde::Serialize)]
#[qubit::ts(tag = "to", rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum PlacedownTo {
  Place { x: f32, y: f32, z: Option<i16> },
}

#[derive(Debug, Clone, serde::Deserialize, serde::Serialize)]
#[qubit::ts(rename_all = "camelCase")]
pub struct PlaceDown {
  pub nozzle_id: u8,

  #[serde(flatten)]
  pub to: PlacedownTo,
}

impl PlacedownTo {
  fn coords(&self) -> crate::Result<(f32, f32, i16)> {
    let z = nozzle::NozzleMoveTo::DOWN_POS;
    match *self {
      Self::Place { x, y, z: given_z } => Ok((x, y, given_z.unwrap_or(z))),
    }
  }
}

pub async fn placedown(args: &PlaceDown) -> crate::Result<()> {
  let nzid = args.nozzle_id;
  let (x, y, z) = args.to.coords()?;

  head::move_and_wait(head::HeadMoveTo::new(x, y, head::Align::Nozzle(nzid))).await?;

  nozzle::move_to(&nozzle::NozzleMoveTo::to(nzid, z)).await?;
  nozzle::action(nzid, &nozzle::NozzleAction::SuckStop).await?;
  nozzle::move_to(&nozzle::NozzleMoveTo::up(nzid)).await?;

  Ok(())
}
