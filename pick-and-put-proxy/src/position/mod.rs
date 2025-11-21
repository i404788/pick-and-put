use feox_db::Table;

use crate::database::Feeder;

#[qubit::ts]
#[derive(Debug, Clone, Copy, serde::Deserialize, serde::Serialize)]
pub enum Position {
  Feeder(#[ts(as = "String")] ulid::Ulid),
  OnPcb {
    x: f64,
    y: f64,
    pcb_width: f64,
    pcb_height: f64,
  },
  CameraBack,
  CameraFront,
  Wastebasket,
  Pcb,
}

pub const CAM_FRONT: (f64, f64) = (319.0, 7.3);
pub const CAM_BACK: (f64, f64) = (320.4, 514.822);

impl Position {
  // const FEEDER_1_17: (f64, f64) = (-66.52499, 6.5730003);
  // const FEEDER_18_33: (f64, f64) = (374.119, 6.5730003);

  // const FEEDER_34_50: (f64, f64) = (-71.4, 515.537);
  // const FEEDER_51_66: (f64, f64) = (369.535, 515.537);

  // const FEEDER_OFFSET: f64 = 21.0;

  pub const WASTE: (f64, f64) = (350.0, 400.0);

  const BOARD_BOTTOM_RIGHT: (f64, f64) = (532.1, 91.3);

  // FIXME: allow for table-cache
  pub fn get_xy(&self) -> crate::Result<(f64, f64)> {
    let result = match self {
      // Position::Feeder(feeder_id) => {
      //   let (start_x, y) = match feeder_id {
      //     1..=17 => Position::FEEDER_1_17,
      //     18..=33 => Position::FEEDER_18_33,
      //     34..=50 => Position::FEEDER_34_50,
      //     51..=66 => Position::FEEDER_51_66,

      //     _ => {
      //       return Err(crate::PnpError::BadRequest(
      //         "Feeder ID must be 1-66".to_string(),
      //       ));
      //     }
      //   };

      //   let offset_times = match feeder_id {
      //     1..=17 => feeder_id - 1,
      //     18..=33 => feeder_id - 18,
      //     34..=50 => feeder_id - 34,
      //     51..=66 => feeder_id - 51,
      //     _ => unreachable!(),
      //   };

      //   let offset_x = Position::FEEDER_OFFSET * offset_times as f64;
      //   (start_x + offset_x, y)
      // }
      Position::Feeder(feeder_id) => {
        let table: Table<Feeder> = Table::<Feeder>::new();
        // let feeder_id = Ulid::from_string(&feeder_id)?;
        let entry = table.get_one(*feeder_id)?;
        let feeder = entry.unarchived()?;

        (
          feeder.origin.position.x as f64,
          feeder.origin.position.y as f64,
        )
      }
      Position::OnPcb {
        x,
        y,
        pcb_width,
        pcb_height,
      } => {
        let board_start_x = Self::BOARD_BOTTOM_RIGHT.0;
        let board_start_y = Self::BOARD_BOTTOM_RIGHT.1;

        (
          board_start_x - pcb_width + x,
          board_start_y + (pcb_height - y),
        )
      }

      Position::CameraBack => CAM_BACK,
      Position::CameraFront => CAM_FRONT,
      Position::Wastebasket => Position::WASTE,
      Position::Pcb => todo!(),
    };

    Ok(result)
  }

  pub fn into_xy(self) -> crate::Result<(f64, f64)> {
    self.get_xy()
  }

  pub fn into_point(self) -> crate::Result<nalgebra::Point2<f64>> {
    let (x, y) = self.into_xy()?;
    Ok(nalgebra::Point2::new(x, y))
  }
}

pub mod routes {
  #[qubit::handler(query, name = "positionOf")]
  pub fn position_of(_ctx: crate::RouteCtx, pos: super::Position) -> crate::Result<(f64, f64)> {
    pos.into_xy()
  }
}
