use std::{ops::DerefMut, sync::LazyLock};

use tokio::{sync::Mutex, task::yield_now};

use crate::{
  WatchValue,
  active_run::{ActiveRunContinues, StepCache},
};

static RUNNING_PROGRAM: Mutex<Option<tokio::task::JoinHandle<()>>> = Mutex::const_new(None);

pub static RUN_STATE: LazyLock<WatchValue<ActiveRunContinues>> =
  LazyLock::new(|| WatchValue::new(ActiveRunContinues::None));

pub async fn start_run_continues(to: ActiveRunContinues) {
  RUN_STATE.replace(to).await;

  // TODO: why not spawn task?
  if !RUN_STATE.cloned().await.is_none() {
    if let Some(old_task) = RUNNING_PROGRAM
      .lock()
      .await
      .replace(tokio::spawn(run_continues()))
    {
      old_task.abort();
    }
  } else if let Some(handle) = RUNNING_PROGRAM.lock().await.take() {
    // FIXME: seems like the thread freezes here?
    log::error!("Run continues is still running, aborting previous run");
    handle.abort();
  }
}

async fn run_continues() {
  let cache = StepCache::default();
  loop {
    if super::ACTIVE_RUN.cloned().await.is_none() {
      log::error!("No active program to run continues");
      return;
    };

    if RUN_STATE.cloned().await.is_none() {
      log::info!("Run continues is disabled, stopping execution");
      return;
    }

    if let Err(e) = super::active_run_next(&cache).await {
      log::error!("Error in active program step: {e}");

      {
        RUN_STATE.replace(ActiveRunContinues::None).await;
        let mut lock = super::ACTIVE_RUN.write().await;
        if let Some(p) = lock.deref_mut() {
          p.run_error = Some(format!("{e}"));
        };
      }

      return;
    }

    let Some(program) = super::ACTIVE_RUN.cloned().await else {
      log::error!("Program disappeared whilst running contineusly");
      return;
    };

    match RUN_STATE.cloned().await.clone() {
      // Handled by the error case above.
      ActiveRunContinues::Errored(_) => unreachable!(),

      // just keep running
      ActiveRunContinues::CompleteAll => {}

      ActiveRunContinues::CompleteOne => {
        if matches!(program.next, super::ActiveRunNext::ConveyerMove) {
          RUN_STATE.replace(ActiveRunContinues::None).await;
          return;
        }
      }

      ActiveRunContinues::None => {
        log::info!("Run continues was disabled, stopping execution");
        return;
      }

      ActiveRunContinues::Step(until) => {
        if let super::ActiveRunNext::Step { step, .. } = program.next
          && step == until
        {
          RUN_STATE.replace(ActiveRunContinues::None).await;
          return;
        }
      }
    }

    yield_now().await;
  }
}
