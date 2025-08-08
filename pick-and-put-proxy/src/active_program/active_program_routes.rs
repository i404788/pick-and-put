use futures::Stream;

use crate::{
  RouteCtx,
  active_program::{ActiveProgram, RUNNING_PROGRAM, compile_program::CompileProgramArgs},
  make_router,
};

#[warn(missing_docs)]
#[qubit_macros::handler(query)]
async fn get(_ctx: RouteCtx) -> crate::Result<Option<super::ActiveProgram>> {
  Ok(super::ACTIVE_PROGRAM.get().await.clone())
}

#[qubit_macros::handler(subscription)]
async fn sub(_ctx: RouteCtx) -> impl Stream<Item = Option<ActiveProgram>> {
  super::ACTIVE_PROGRAM.subscribe().await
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
  Ok(super::ACTIVE_PROGRAM.get().await.clone().unwrap())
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
  runContinues
);
