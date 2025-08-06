use futures::Stream;

use crate::{
  RouteCtx,
  active_program::{ActiveProgram, compile_program::CompileProgramArgs},
  make_router,
};

#[warn(missing_docs)]
#[qubit_macros::handler(query)]
async fn get(_ctx: RouteCtx) -> crate::Result<Option<super::ActiveProgram>> {
  Ok(super::ACTIVE_PROGRAM.get().await.clone())
}

#[qubit_macros::handler(subscription)]
async fn subscribe(_ctx: RouteCtx) -> impl Stream<Item = Option<ActiveProgram>> {
  super::ACTIVE_PROGRAM.subscribe().await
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

make_router!(
  //
  get, subscribe, compile, stepOnce
);
