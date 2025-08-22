use tokio::task::yield_now;

use crate::active_program::RunContinuesUntil;

macro_rules! quit_running {
  () => {
    super::ACTIVE_PROGRAM
      .modify(|p| {
        if let Some(program) = p {
          program.run_continues = RunContinuesUntil::None;
        }
      })
      .await
      .unwrap();

    log::error!("Disabled running continues");
    return;
  };
  ($error: ident) => {
    super::ACTIVE_PROGRAM
      .modify(|p| {
        if let Some(program) = p {
          program.run_continues = RunContinuesUntil::None;
          program.run_error = Some($error.to_string());
        }
      })
      .await
      .unwrap();

    log::error!("Disabled running continues");
    return;
  };
}

pub async fn run_continues() {
  loop {
    let Some(program) = super::ACTIVE_PROGRAM.cloned().await else {
      log::error!("No active program to run continues");
      return;
    };

    if program.run_continues.is_none() {
      log::info!("Run continues is disabled, stopping execution");
      return;
    }

    if let Err(e) = super::active_program_step_once().await {
      log::error!("Error in active program step: {e}");
      quit_running!(e);
    }

    let Some(program) = super::ACTIVE_PROGRAM.cloned().await else {
      log::error!("Program disappeared whilst running contineusly");
      return;
    };

    match program.run_continues {
      RunContinuesUntil::CompleteAll => {
        // just keep running
      }
      RunContinuesUntil::CompleteOne => {
        if matches!(program.next, super::ActiveProgramNext::DetectMatrix) {
          quit_running!();
        }
      }

      RunContinuesUntil::None => {
        log::info!("Run continues was disabled, stopping execution");
        quit_running!();
      }

      RunContinuesUntil::Step(until) => {
        if let super::ActiveProgramNext::Step { step } = program.next
          && step == until
        {
          quit_running!();
        }
      }
    }

    yield_now().await;
  }
}
