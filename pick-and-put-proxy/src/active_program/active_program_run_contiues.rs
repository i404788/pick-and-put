use std::{ops::DerefMut, sync::LazyLock};

use tokio::{sync::Mutex, task::yield_now};

use crate::{WatchValue, active_program::RunContinuesState};

static RUNNING_PROGRAM: Mutex<Option<tokio::task::JoinHandle<()>>> = Mutex::const_new(None);

pub static RUN_STATE: LazyLock<WatchValue<RunContinuesState>> =
  LazyLock::new(|| WatchValue::new(RunContinuesState::None));

pub async fn get_running_continues() -> RunContinuesState {
  RUN_STATE.read().await.clone()
}

pub async fn take_running_continues() -> RunContinuesState {
  RUN_STATE.replace(RunContinuesState::None).await
}

pub async fn start_run_continues(to: RunContinuesState) {
  RUN_STATE.replace(to).await;

  // TODO: why not spawn task?
  if !RUN_STATE.read().await.is_none() {
    if let Some(handle) = RUNNING_PROGRAM.lock().await.take() {
      log::error!("Run continues is already running, aborting previous run");
      handle.await.unwrap();
    }

    RUNNING_PROGRAM
      .lock()
      .await
      .replace(tokio::spawn(run_continues()));
  }

  if RUN_STATE.read().await.is_none()
    && let Some(handle) = RUNNING_PROGRAM.lock().await.take()
  {
    handle.await.unwrap();
  }
}

async fn run_continues() {
  loop {
    if super::ACTIVE_PROGRAM.read().await.is_none() {
      log::error!("No active program to run continues");
      return;
    };

    if RUN_STATE.read().await.is_none() {
      log::info!("Run continues is disabled, stopping execution");
      return;
    }

    if let Err(e) = super::active_program_step_once().await {
      log::error!("Error in active program step: {e}");
      RUN_STATE.replace(RunContinuesState::None).await;

      {
        let mut lock = super::ACTIVE_PROGRAM.write().await;
        if let Some(p) = lock.deref_mut() {
          p.run_error = Some(format!("{e}"));
        };
      }

      return;
    }

    let Some(program) = super::ACTIVE_PROGRAM.cloned().await else {
      log::error!("Program disappeared whilst running contineusly");
      return;
    };

    match RUN_STATE.read().await.clone() {
      // Handled by the error case above.
      RunContinuesState::Errored(_) => unreachable!(),

      // just keep running
      RunContinuesState::CompleteAll => {}

      RunContinuesState::CompleteOne => {
        if matches!(program.next, super::ActiveProgramNext::DetectMatrix) {
          RUN_STATE.replace(RunContinuesState::None).await;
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
          RUN_STATE.replace(RunContinuesState::None).await;
          return;
        }
      }
    }

    yield_now().await;
  }
}
