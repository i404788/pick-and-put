use std::ops::DerefMut;

use futures::Stream;
use nalgebra::Point2;

use crate::{
  camera,
  database::ImageEntry,
  head::{self, move_wait},
  make_router,
  nozzle::get_nozzleman,
  position::Position,
};

use super::*;

#[inline(always)]
async fn get_program() -> crate::Result<ActiveRun> {
  super::ACTIVE_RUN
    .cloned()
    .await
    .clone()
    .ok_or(crate::PnpError::NoActiveRun)
}

#[inline(always)]
async fn active_program_align(
  pcb_x: f64,
  pcb_y: f64,
  nozzle_id: Option<u8>,
) -> crate::Result<Point2<f64>> {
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
      pcb_width: pcb_width as f64,
      pcb_height: pcb_height as f64,
    }
    .into_point();
  }

  Position::OnPcb {
    x: point.x,
    y: point.y,
    pcb_width: pcb_width as f64,
    pcb_height: pcb_height as f64,
  }
  .into_point()
}

#[warn(missing_docs)]
#[qubit::handler(query)]
async fn get(_ctx: ()) -> crate::Result<Option<ActiveRun>> {
  Ok(ACTIVE_RUN.cloned().await)
}

#[qubit::handler(subscription)]
async fn sub(_ctx: ()) -> impl Stream<Item = Option<ActiveRun>> {
  ACTIVE_RUN.stream()
}

#[warn(missing_docs)]
#[qubit::handler(mutation)]
async fn remove(_ctx: ()) -> crate::Result<()> {
  ACTIVE_RUN.replace(None).await;
  Ok(())
}

#[qubit::handler(mutation)]
async fn compile(
  _ctx: (),
  args: active_run_compile::ActiveRunCompileArgs,
) -> crate::Result<ActiveRun> {
  let program = active_run_compile::compile_program_steps(args)?;
  ACTIVE_RUN.replace(Some(program.clone())).await;

  Ok(program)
}

#[qubit::handler(mutation, name = "setSpeed")]
async fn set_speed(_ctx: (), speed: f32) -> crate::Result<()> {
  let mut lock = ACTIVE_RUN.write().await;
  if let Some(p) = lock.deref_mut() {
    p.speed_prec = speed;
  };

  Ok(())
}

#[qubit::handler(mutation, name = "stepOnce")]
async fn step_once(_ctx: ()) -> crate::Result<()> {
  let cache = StepCache::default();
  active_run_next::active_run_next(&cache).await
}

#[qubit::handler(mutation, name = "stepTo")]
async fn step_to(_ctx: (), next: active_run_next::ActiveRunNext) -> crate::Result<()> {
  let mut active = get_program().await?;

  active.next = next;
  ACTIVE_RUN.replace(Some(active)).await;

  Ok(())
}

#[qubit::handler(mutation, name = "pcbXYCapture")]
async fn pcb_xy_capture(
  _ctx: (),
  x: f64,
  y: f64,
  nozzle_id: Option<u8>,
) -> crate::Result<ImageEntry> {
  let point = active_program_align(x, y, nozzle_id).await?;
  move_wait(head::HeadMoveTo {
    x: point.x,
    y: point.y,
    align: head::Align::CamRight,
    speed: None,
    acceleration: None,
  })
  .await?;

  let image = camera::capture(
    crate::CameraSide::Right,
    &camera::CaptureArgs {
      brightness_prec: Some(0.2),
      flash_middle: Some(false),
      flash_inner: Some(false),
      flash_outer: Some(true),
      force_size: None,
      z_offset: None,
    },
  )
  .await?;

  Ok(image.into())
}

#[qubit::handler(mutation, name = "pcbXYPoint")]
async fn pcb_xy_point(_ctx: (), x: f64, y: f64, nozzle_id: u8) -> crate::Result<()> {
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
async fn realign_current(_ctx: ()) -> crate::Result<()> {
  {
    let program = get_program().await?;
    if !matches!(program.next, active_run_next::ActiveRunNext::ConveyerMove) {
      return Err(crate::PnpError::UnexpectedError(
        "Cannot reuse PCB when not in ConveyerMove state".to_string(),
      ));
    }

    if !matches!(
      active_run_step_continues::RUN_STATE.cloned().await,
      ActiveRunContinues::None
    ) {
      return Err(crate::PnpError::UnexpectedError(
        "Cannot realign current PCB when run continues is active".to_string(),
      ));
    }

    {
      let mut lock = ACTIVE_RUN.write().await;
      if let Some(p) = lock.deref_mut() {
        p.next = active_run_next::ActiveRunNext::RealignCurrent;
      };
    }
  }

  let cache = StepCache::default();
  active_run_next::active_run_next(&cache).await
}

#[qubit::handler(mutation, name = "runContinuesSet")]
async fn run_continues_set(_ctx: (), to: ActiveRunContinues) -> crate::Result<()> {
  if ACTIVE_RUN.cloned().await.is_none() {
    return Err(crate::PnpError::NoActiveRun);
  }

  active_run_step_continues::start_run_continues(to).await;
  Ok(())
}

#[qubit::handler(query, name = "runContinuesGet")]
async fn run_continues_get(_ctx: ()) -> crate::Result<ActiveRunContinues> {
  Ok(active_run_step_continues::RUN_STATE.cloned().await)
}

#[qubit::handler(subscription, name = "runContinuesSub")]
async fn run_continues_sub(_ctx: ()) -> impl Stream<Item = ActiveRunContinues> {
  active_run_step_continues::RUN_STATE.stream()
}

#[qubit::handler(query, name = "getMatrix")]
async fn get_matrix(_ctx: (), nozzle_id: Option<u8>) -> crate::Result<String> {
  // Get the current active program
  let program = get_program().await?;

  let mut result = nalgebra::Matrix3::identity();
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

#[qubit::handler(subscription, name = "subLogs")]
async fn sub_logs() -> impl Stream<Item = Vec<RunLog>> {
  use super::run_logs::ACTIVE_RUN_LOGS;
  ACTIVE_RUN_LOGS.stream()
}

make_router!(
  //
  get,
  sub,
  remove,
  compile,
  step_to,
  step_once,
  realign_current,
  run_continues_set,
  run_continues_get,
  run_continues_sub,
  pcb_xy_capture,
  pcb_xy_point,
  get_matrix,
  set_speed,
  sub_logs
);
