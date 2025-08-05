#[qubit_macros::ts]
#[derive(Debug, Clone, Copy, serde::Deserialize, serde::Serialize)]
pub enum Position {
  Feeder(u8),
  OnBoard { x: f32, y: f32, board_width: f32 },
  CameraBack,
  CameraFront,
  Wastebasket,
  Pcb,
}

impl Position {
  const FEEDER_BACK: (f32, f32) = (-67.587, 513.0);
  const FEEDER_FRONT: (f32, f32) = (-67.587, 11.331);
  const FEEDER_OFFSET: f32 = 21.0;

  const CAM_FRONT: (f32, f32) = (319.0, 8.0);
  const CAM_BACK: (f32, f32) = (320.5, 515.5);

  const WASTE: (f32, f32) = (350.0, 400.0);

  const BOARD_BOTTOM_RIGHT: (f32, f32) = (0.0, 0.0);

  pub fn into_xy(self) -> crate::Result<(f32, f32)> {
    let result = match self {
      Position::Feeder(feeder_id) => {
        let (start_x, y) = match feeder_id {
          1..=33 => Position::FEEDER_FRONT,
          34..=66 => Position::FEEDER_BACK,
          _ => {
            return Err(crate::PnpError::BadRequest(
              "Feeder ID must be 1-66".to_string(),
            ));
          }
        };

        let offset_x = Position::FEEDER_OFFSET * (feeder_id - 1) as f32;
        (start_x + offset_x, y)
      }

      Position::OnBoard { x, y, board_width } => {
        let board_start_x = Self::BOARD_BOTTOM_RIGHT.0 - board_width;
        let board_start_y = Self::BOARD_BOTTOM_RIGHT.1;

        (board_start_x + x, board_start_y + y)
      }

      Position::CameraBack => Position::CAM_BACK,
      Position::CameraFront => Position::CAM_FRONT,
      Position::Wastebasket => Position::WASTE,
      Position::Pcb => todo!(),
    };

    Ok(result)
  }
}

pub mod routes {
  #[qubit_macros::handler(query)]
  pub fn position_of(_ctx: crate::RouteCtx, pos: super::Position) -> crate::Result<(f32, f32)> {
    pos.into_xy()
  }
}
