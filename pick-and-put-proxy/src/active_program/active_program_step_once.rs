use futures::try_join;
use imageproc::image::GrayImage;

use crate::{
  position::Position,
  vision::{OffsetMatrix, fiducial_matrix},
};

pub async fn active_program_step_once() -> crate::Result<()> {
  let mut active = super::ACTIVE_PROGRAM
    .get()
    .await
    .ok_or(crate::PnpError::NoActiveProgram)?;

  let (board_width, board_height) = active.program.board_size;

  match active.step {
    super::ActiveProgramStep::Initialize => {
      crate::head::initialize(false).await?;
      crate::nozzle::reset().await?;
      crate::conveyor::conveyor_set_track_size(board_height).await?;

      active.step = super::ActiveProgramStep::ConveyerMove;
    }

    super::ActiveProgramStep::ConveyerMove => {
      use crate::conveyor::{ConveyorAction as Action, conveyor_action};

      conveyor_action(&Action::Unblock).await?;

      try_join!(
        // First move the board out
        move_conveyer(3, board_width as u16),
        move_conveyer(4, board_width as u16)
      )?;

      conveyor_action(&Action::Block).await?;

      try_join!(
        // Then lets move the board in
        move_conveyer(1, board_width as u16),
        move_conveyer(2, board_width as u16),
        move_conveyer(3, board_width as u16),
      )?;

      active.matrix = None;
      active.step = super::ActiveProgramStep::DetectMatrix;
    }
    super::ActiveProgramStep::DetectMatrix => {
      use crate::head::{HeadMoveTo, move_and_wait};
      let mut matrixes: Vec<OffsetMatrix> = Vec::new();

      for (x, y) in active.program.fiducials {
        let (x, y) = Position::OnBoard { x, y, board_width }.into_xy()?;

        move_and_wait(HeadMoveTo {
          x,
          y,
          align: crate::head::Align::CamRight,
          ..Default::default()
        })
        .await?;

        let image: GrayImage = crate::camera::capture(
          crate::CameraSide::Right,
          &crate::camera::CaptureArgs::flash(),
        )
        .await?
        .try_into()?;

        matrixes.push(fiducial_matrix(image)?);
      }

      active.matrix = Some(OffsetMatrix::mean_of(&matrixes));
      active.step = super::ActiveProgramStep::Step(0);
    }

    super::ActiveProgramStep::Step(_) => todo!(),
  };

  Ok(())
}

async fn move_conveyer(track: u8, board_size: u16) -> crate::Result<()> {
  use crate::conveyor::{Move, conveyor_move};

  // TODO: Maybe more times than 1 step?
  conveyor_move(&Move {
    track,
    board_size,
    board_steps: Some(1.0),
    ..Default::default()
  })
  .await?;

  Ok(())
}
