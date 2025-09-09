use tokio::{sync::Mutex, task::yield_now};

use crate::active_program::{ACTIVE_PROGRAM, RunContinuesState};

static RUNNING_PROGRAM: Mutex<Option<tokio::task::JoinHandle<()>>> = Mutex::const_new(None);
static RUN_STATE: Mutex<RunContinuesState> = Mutex::const_new(RunContinuesState::None);

pub async fn get_running_continues() -> RunContinuesState {
  RUN_STATE.lock().await.clone()
}

pub async fn take_running_continues() -> RunContinuesState {
  let mut state = RUN_STATE.lock().await;
  let old = state.clone();
  *state = RunContinuesState::None;
  old
}

pub async fn start_run_continues(to: RunContinuesState) {
  let mut state = RUN_STATE.lock().await;
  *state = to;

  if !state.is_none() {
    if let Some(handle) = RUNNING_PROGRAM.lock().await.take() {
      if !handle.is_finished() {
        log::error!("Run continues is already running, aborting previous run");
        handle.await;
      }
    }

    RUNNING_PROGRAM
      .lock()
      .await
      .replace(tokio::spawn(run_continues()));
  }

  if state.is_none() {
    if let Some(handle) = RUNNING_PROGRAM.lock().await.take() {
      handle.await;
    }
  }
}

async fn run_continues() {
  loop {
    if super::ACTIVE_PROGRAM.lock().await.is_none() {
      log::error!("No active program to run continues");
      return;
    };

    if RUN_STATE.lock().await.is_none() {
      log::info!("Run continues is disabled, stopping execution");
      return;
    }

    if let Err(e) = super::active_program_step_once().await {
      log::error!("Error in active program step: {e}");
      *RUN_STATE.lock().await = RunContinuesState::None;
      ACTIVE_PROGRAM
        .modify(|p| {
          if let Some(p) = p {
            p.run_error = Some(format!("{e}"));
          }
        })
        .await;

      return;
    }

    let Some(program) = super::ACTIVE_PROGRAM.cloned().await else {
      log::error!("Program disappeared whilst running contineusly");
      return;
    };

    match RUN_STATE.lock().await.clone() {
      // Handled by the error case above.
      RunContinuesState::Errored(_) => unreachable!(),

      // just keep running
      RunContinuesState::CompleteAll => {}

      RunContinuesState::CompleteOne => {
        if matches!(program.next, super::ActiveProgramNext::DetectMatrix) {
          *RUN_STATE.lock().await = RunContinuesState::None;
          return;
        }
      }

      RunContinuesState::None => {
        log::info!("Run continues was disabled, stopping execution");
        return;
      }

      RunContinuesState::Step(until) => {
        if let super::ActiveProgramNext::Step { step } = program.next
          && step == until
        {
          *RUN_STATE.lock().await = RunContinuesState::None;
          return;
        }
      }
    }

    yield_now().await;
  }
}
