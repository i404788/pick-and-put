use log::warn;
use pick_and_put_lib::{
  PnpError,
  messages::{ActiveProgramErrored, ActiveProgramStatus, ActiveProgramSteps},
  requests::{ActiveProgramSet, ReqInner, Request},
};
use tokio::sync::{MappedMutexGuard, MutexGuard};

use crate::SimpleWs;

#[derive(Default, Debug, Clone)]
pub struct ActiveProgram {
  steps: Vec<Request>,
  paused: bool,
  current_step: usize,
}

impl ActiveProgram {
  pub fn status(&self) -> ActiveProgramStatus {
    ActiveProgramStatus {
      set: true,
      is_paused: self.paused,
      current_step: self.current_step,
      total_steps: self.steps.len(),
    }
  }

  pub fn status_steps(&self) -> ActiveProgramSteps {
    ActiveProgramSteps {
      steps: self.steps.clone(),
    }
  }
}

static RUNNING: tokio::sync::Mutex<bool> = tokio::sync::Mutex::const_new(false);

static ACTIVE_PROGRAM: tokio::sync::Mutex<Option<ActiveProgram>> =
  tokio::sync::Mutex::const_new(None);

pub async fn get_program<'a>() -> Result<MappedMutexGuard<'a, ActiveProgram>, PnpError> {
  let program = ACTIVE_PROGRAM.lock().await;
  if program.is_none() {
    return Err(PnpError::ActiveProgramNotSet);
  }

  Ok(MutexGuard::map(program, |p| p.as_mut().unwrap()))
}

pub async fn replace_program(args: &ActiveProgramSet) -> Result<(), PnpError> {
  let mut program = ACTIVE_PROGRAM.lock().await;
  *program = Some(ActiveProgram {
    steps: args.0.steps.clone(),
    current_step: 0,
    paused: true,
  });

  Ok(())
}

pub async fn set_current_step(step: usize) -> Result<(), PnpError> {
  let mut program = get_program().await?;
  program.current_step = step;

  Ok(())
}

pub async fn set_paused(to: bool) -> Result<(), PnpError> {
  let mut program = get_program().await?;
  program.paused = to;

  Ok(())
}

pub async fn get_status() -> Result<ActiveProgramStatus, PnpError> {
  let program = ACTIVE_PROGRAM.lock().await;
  Ok(program.as_ref().map(|p| p.status()).unwrap_or_default())
}

pub async fn get_steps() -> Result<ActiveProgramSteps, PnpError> {
  let program = ACTIVE_PROGRAM.lock().await;
  Ok(
    program
      .as_ref()
      .map(|p| p.status_steps())
      .unwrap_or_default(),
  )
}

pub async fn program_run(ws: &mut SimpleWs<'_>, req: &Request) -> Result<(), PnpError> {
  *RUNNING.blocking_lock() = true;
  loop {
    if get_program().await?.paused {
      break;
    }

    if let Err(e) = Box::pin(program_step_once(ws, req)).await {
      *RUNNING.blocking_lock() = false;
      return Err(e);
    };
  }

  *RUNNING.blocking_lock() = false;
  Ok(())
}

pub async fn program_step_once(ws: &mut SimpleWs<'_>, req: &Request) -> Result<(), PnpError> {
  *RUNNING.blocking_lock() = true;
  let result = Box::pin(program_step_once_impl(ws, req)).await;
  *RUNNING.blocking_lock() = false;

  result
}

async fn program_step_once_impl(ws: &mut SimpleWs<'_>, req: &Request) -> Result<(), PnpError> {
  let step = {
    let program = get_program().await?;

    if program.paused {
      warn!("Active program is paused, but step_once was called. Ignoring.");
      return Ok(());
    }

    let Some(step) = program.steps.get(program.current_step) else {
      warn!("Active program has no steps, but step_once was called. Ignoring.");
      return Ok(());
    };

    if matches!(
      step.inner(),
      ReqInner::ActiveProgramGetStatus(_)
        | ReqInner::ActiveProgramGetSteps(_)
        | ReqInner::ActiveProgramPause(_)
        | ReqInner::ActiveProgramSet(_)
        | ReqInner::ActiveProgramStart(_)
        | ReqInner::ActiveProgramStepOnce(_)
        | ReqInner::ActiveProgramToStep(_)
    ) {
      warn!("Program control request inside active program. Ignoring.");
      return Ok(());
    }

    step.clone()
  };

  // match super::execute_command(ws, &step.same_tag(req.tag())).await {
  //   Ok(()) => {
  //     let mut program = get_program().await?;
  //     program.current_step += 1;
  //     if program.current_step >= program.steps.len() {
  //       program.current_step = 0;
  //     }

  //     ws.respond_to(req, program.status()).await?;
  //   }

  //   Err(e) => {
  //     warn!("Error executing step: {e}");
  //     let mut program = get_program().await?;
  //     program.paused = true;

  //     let resp = ActiveProgramErrored {
  //       png: None, // TODO: Capture a screenshot if possible
  //       message: e.to_string(),
  //       step: program.current_step,
  //       total_steps: program.steps.len(),
  //     };

  //     ws.respond_to(req, resp).await?;
  //   }
  // }

  Ok(())
}
