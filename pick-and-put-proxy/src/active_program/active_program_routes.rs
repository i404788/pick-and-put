use futures::Stream;

use crate::{
  RouteCtx,
  active_program::{ActiveProgram, compile_program::CompileProgramArgs},
};

#[qubit_macros::handler(query)]
pub async fn active_program_get(_ctx: RouteCtx) -> crate::Result<Option<super::ActiveProgram>> {
  Ok(super::ACTIVE_PROGRAM.get().await.clone())
}

#[qubit_macros::handler(subscription)]
pub async fn active_program_sub(_ctx: RouteCtx) -> impl Stream<Item = Option<ActiveProgram>> {
  super::ACTIVE_PROGRAM.subscribe().await
}

#[qubit_macros::handler(query)]
pub async fn active_program_compile(
  _ctx: RouteCtx,
  args: CompileProgramArgs,
) -> crate::Result<ActiveProgram> {
  let program = super::compile_program::compile_program_steps(args)?;
  super::ACTIVE_PROGRAM.set(Some(program.clone()));

  Ok(program)
}
