use std::ops::DerefMut;

use futures::Stream;
use nalgebra::Point2;

use crate::{
  RouteCtx,
  active_program::{
    ACTIVE_PROGRAM, ActiveProgram, ActiveProgramNext, RunContinuesState,
    active_program_run_contiues::{RUN_STATE, get_running_continues, start_run_continues},
    compile_program::CompileProgramArgs,
  },
  camera,
  database::ImageEntry,
  head::{self, move_wait},
  make_router,
  nozzle::get_nozzleman,
  position::Position,
};

#[inline(always)]
pub async fn get_program() -> crate::Result<super::ActiveProgram> {
  super::ACTIVE_PROGRAM
    .cloned()
    .await
    .clone()
    .ok_or(crate::PnpError::NoActiveProgram)
}

#[inline(always)]
pub async fn active_program_align(
  pcb_x: f32,
  pcb_y: f32,
  nozzle_id: Option<u8>,
) -> crate::Result<Point2<f32>> {
  let active = get_program().await?;
  let (pcb_width, pcb_height) = active.program.board_size;

  let mut point = nalgebra::Point2::new(pcb_x, pcb_y);
  if let Some(ref matrix) = active.matrix_pcb {
    point = matrix.transform_point(&point)
  } else {
    log::warn!("No matrix PCB found, using raw point {point:?} without transformation");
  };

  if let Some(scan) = nozzle_id.and_then(|id| active.matrix_nozzles.get(&id)) {
    let point = point + scan.rotation_matrix() * -scan.vector2();

    return Position::OnPcb {
      x: point.x,
      y: point.y,
      pcb_width,
      pcb_height,
    }
    .into_point();
  }

  Position::OnPcb {
    x: point.x,
    y: point.y,
    pcb_width,
    pcb_height,
  }
  .into_point()
}

#[warn(missing_docs)]
#[qubit::handler(query)]
async fn get(_ctx: RouteCtx) -> crate::Result<Option<super::ActiveProgram>> {
  Ok(super::ACTIVE_PROGRAM.cloned().await)
}

#[qubit::handler(subscription)]
async fn sub(_ctx: RouteCtx) -> impl Stream<Item = Option<ActiveProgram>> {
  super::ACTIVE_PROGRAM.stream()
}

#[warn(missing_docs)]
#[qubit::handler(mutation)]
async fn remove(_ctx: RouteCtx) -> crate::Result<()> {
  super::ACTIVE_PROGRAM.replace(None).await;
  Ok(())
}

#[qubit::handler(mutation)]
async fn compile(_ctx: RouteCtx, args: CompileProgramArgs) -> crate::Result<ActiveProgram> {
  let program = super::compile_program::compile_program_steps(args)?;
  super::ACTIVE_PROGRAM.replace(Some(program.clone())).await;

  Ok(program)
}

#[qubit::handler(mutation, name = "setSpeed")]
async fn set_speed(_ctx: RouteCtx, speed: f32) -> crate::Result<()> {
  let mut lock = super::ACTIVE_PROGRAM.write().await;
  if let Some(p) = lock.deref_mut() {
    p.speed_prec = speed;
  };

  Ok(())
}

#[qubit::handler(mutation, name = "saveArgs")]
async fn save_args(_ctx: RouteCtx, args: CompileProgramArgs) -> crate::Result<()> {
  super::compile_program::save_compile_args(args)?;
  Ok(())
}

#[qubit::handler(mutation, name = "stepOnce")]
async fn step_once(_ctx: RouteCtx) -> crate::Result<ActiveProgram> {
  super::active_program_step_once().await?;
  get_program().await
}

#[qubit::handler(mutation, name = "stepTo")]
async fn step_to(_ctx: RouteCtx, next: ActiveProgramNext) -> crate::Result<()> {
  let mut active = get_program().await?;

  active.next = next;
  super::ACTIVE_PROGRAM.replace(Some(active)).await;

  Ok(())
}

#[qubit::handler(mutation, name = "pcbXYCapture")]
async fn pcb_xy_capture(
  _ctx: RouteCtx,
  x: f32,
  y: f32,
  nozzle_id: Option<u8>,
) -> crate::Result<ImageEntry> {
  let point = active_program_align(x, y, nozzle_id).await?;
  move_wait(head::HeadMoveTo {
    x: point.x,
    y: point.y,
    align: head::Align::CamRight,
    speed: Some(800.0),
    acceleration: Some(3000.0),
  })
  .await?;

  let image = camera::capture(
    crate::CameraSide::Right,
    &camera::CaptureArgs {
      brightness_prec: Some(0.2),
      flash_middle: Some(false),
      flash_inner: Some(false),
      flash_outer: Some(true),
    },
  )
  .await?;

  Ok(image.into())
}

#[qubit::handler(mutation, name = "pcbXYPoint")]
async fn pcb_xy_point(_ctx: RouteCtx, x: f32, y: f32, nozzle_id: u8) -> crate::Result<()> {
  let point = active_program_align(x, y, Some(nozzle_id)).await?;
  move_wait(head::HeadMoveTo {
    x: point.x,
    y: point.y,
    align: head::Align::Nozzle(nozzle_id),
    ..Default::default()
  })
  .await?;

  get_nozzleman()
    .await
    .move_nozzle(nozzle_id, 1.5, None, None)
    .await?;

  Ok(())
}

/// Re uses the current PCB that is on the conveyor belt.
/// It also realigns the PCB by moving it back and forth once so its tightly aligned with the blocker.
///
#[qubit::handler(mutation, name = "realignCurrent")]
async fn realign_current(_ctx: RouteCtx) -> crate::Result<ActiveProgram> {
  use super::ActiveProgramNext;

  let program = get_program().await?;
  if !matches!(program.next, ActiveProgramNext::ConveyerMove) {
    return Err(crate::PnpError::UnexpectedError(
      "Cannot reuse PCB when not in ConveyerMove state".to_string(),
    ));
  }

  if !matches!(get_running_continues().await, RunContinuesState::None) {
    return Err(crate::PnpError::UnexpectedError(
      "Cannot realign current PCB when run continues is active".to_string(),
    ));
  }

  {
    let mut lock = super::ACTIVE_PROGRAM.write().await;
    if let Some(p) = lock.deref_mut() {
      p.next = ActiveProgramNext::RealignCurrent;
    };
  }

  super::active_program_step_once().await?;
  get_program().await
}

#[qubit::handler(mutation, name = "runContinuesSet")]
async fn run_continues_set(_ctx: RouteCtx, to: RunContinuesState) -> crate::Result<()> {
  if super::ACTIVE_PROGRAM.cloned().await.is_none() {
    return Err(crate::PnpError::NoActiveProgram);
  }

  start_run_continues(to).await;
  Ok(())
}

#[qubit::handler(query, name = "runContinuesGet")]
pub async fn run_continues_get(_ctx: RouteCtx) -> crate::Result<RunContinuesState> {
  Ok(get_running_continues().await)
}

#[qubit::handler(subscription, name = "runContinuesSub")]
pub async fn run_continues_sub(_ctx: RouteCtx) -> impl Stream<Item = RunContinuesState> {
  RUN_STATE.stream()
}

#[qubit::handler(query, name = "getMatrix")]
pub async fn get_matrix(_ctx: RouteCtx, nozzle_id: Option<u8>) -> crate::Result<String> {
  // Get the current active program
  let program = get_program().await?;

  let mut result = nalgebra::Matrix3::<f32>::identity();
  if let Some(ref matrix_pcb) = program.matrix_pcb {
    result *= matrix_pcb;
  }

  if let Some(matrix_nozzle) = nozzle_id
    .and_then(|id| program.matrix_nozzles.get(&id))
    .map(|n| n.homogeneous_matrix())
  {
    result *= matrix_nozzle;
  }

  Ok(result.to_string())
}

make_router!(
  //
  get,
  sub,
  remove,
  compile,
  save_args,
  step_to,
  step_once,
  realign_current,
  run_continues_set,
  run_continues_get,
  run_continues_sub,
  pcb_xy_capture,
  pcb_xy_point,
  get_matrix,
  set_speed
);
