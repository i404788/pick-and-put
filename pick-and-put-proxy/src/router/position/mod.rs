pub enum Position {
  Feeder(u8),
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

  const WASTE: (f32, f32) = (300.0, 450.0);

  pub fn into_xy(&self) -> crate::Result<(f32, f32)> {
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

      Position::CameraBack => Position::CAM_BACK,
      Position::CameraFront => Position::CAM_FRONT,
      Position::Wastebasket => Position::WASTE,
      Position::Pcb => todo!(),
    };

    Ok(result)
  }
}

impl TryFrom<&Position> for (f32, f32) {
  type Error = crate::PnpError;

  fn try_from(value: &Position) -> crate::Result<Self> {
    value.into_xy()
  }
}
