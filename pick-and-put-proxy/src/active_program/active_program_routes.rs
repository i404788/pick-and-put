use futures::Stream;

use crate::{
  RouteCtx,
  active_program::{
    ACTIVE_PROGRAM, ActiveProgram, RUNNING_PROGRAM, compile_program::CompileProgramArgs,
  },
  images::ImageRef,
  make_router,
};

#[inline(always)]
pub async fn get_program() -> crate::Result<super::ActiveProgram> {
  super::ACTIVE_PROGRAM
    .get()
    .await
    .clone()
    .ok_or(crate::PnpError::NoActiveProgram)
}

#[warn(missing_docs)]
#[qubit_macros::handler(query)]
async fn get(_ctx: RouteCtx) -> crate::Result<Option<super::ActiveProgram>> {
  Ok(super::ACTIVE_PROGRAM.get().await.clone())
}

#[qubit_macros::handler(subscription)]
async fn sub(_ctx: RouteCtx) -> impl Stream<Item = Option<ActiveProgram>> {
  super::ACTIVE_PROGRAM.subscribe().await
}

#[qubit_macros::handler(subscription)]
async fn scannedSub(_ctx: RouteCtx) -> impl Stream<Item = ImageRef> {
  super::SCANNED_IMAGE.subscribe().await
}

#[warn(missing_docs)]
#[qubit_macros::handler(mutation)]
async fn remove(_ctx: RouteCtx) -> crate::Result<()> {
  super::ACTIVE_PROGRAM.set(None).await;
  Ok(())
}

#[qubit_macros::handler(mutation)]
async fn compile(_ctx: RouteCtx, args: CompileProgramArgs) -> crate::Result<ActiveProgram> {
  let program = super::compile_program::compile_program_steps(args)?;
  super::ACTIVE_PROGRAM.set(Some(program.clone())).await;

  Ok(program)
}

#[qubit_macros::handler(mutation)]
async fn stepOnce(_ctx: RouteCtx) -> crate::Result<ActiveProgram> {
  super::active_program_step_once().await?;
  get_program().await
}

/// Re uses the current PCB that is on the conveyor belt.
/// It also realigns the PCB by moving it back and forth once so its tightly aligned with the blocker.
///
#[qubit_macros::handler(mutation)]
async fn realignCurrent(_ctx: RouteCtx) -> crate::Result<ActiveProgram> {
  use super::ActiveProgramNext;

  let program = get_program().await?;
  if !matches!(program.next, ActiveProgramNext::ConveyerMove) {
    return Err(crate::PnpError::UnexpectedError(
      "Cannot reuse PCB when not in ConveyerMove state".to_string(),
    ));
  }

  if program.run_continues {
    return Err(crate::PnpError::UnexpectedError(
      "Cannot realign current PCB when run continues is active".to_string(),
    ));
  }

  ACTIVE_PROGRAM
    .modify(|f| f.as_mut().unwrap().next = ActiveProgramNext::RealignCurrent)
    .await;

  super::active_program_step_once().await?;
  get_program().await
}

#[qubit_macros::handler(mutation)]
async fn runContinues(_ctx: RouteCtx, to: bool) -> crate::Result<ActiveProgram> {
  if super::ACTIVE_PROGRAM.get().await.is_none() {
    return Err(crate::PnpError::NoActiveProgram);
  }

  let result = super::ACTIVE_PROGRAM
    .modify(|p| {
      if let Some(program) = p {
        program.run_continues = to;
        program.run_error = None;
      } else {
        log::warn!("Tried to run continues on an empty active program");
      }
    })
    .await
    .unwrap();

  use crate::active_program::active_program_run_contiues::run_continues;
  let mut running = RUNNING_PROGRAM.lock().unwrap();

  if result.run_continues {
    if let Some(handle) = running.as_ref() {
      log::error!("Run continues is already running, aborting previous run");
      handle.abort();
    }

    running.replace(tokio::spawn(run_continues()));
  }

  if !result.run_continues && running.is_some() {
    running.take();
  }

  Ok(result)
}

make_router!(
  //
  get,
  sub,
  remove,
  compile,
  stepOnce,
  realignCurrent,
  runContinues
);
