use tokio::task::yield_now;

pub async fn run_continues() {
  loop {
    let Some(program) = super::ACTIVE_PROGRAM.get().await else {
      log::error!("No active program to run continues");
      return;
    };

    if !program.run_continues {
      log::info!("Run continues is disabled, stopping execution");
      return;
    }

    if let Err(e) = super::active_program_step_once().await {
      log::error!("Error in active program step: {e}");

      super::ACTIVE_PROGRAM
        .modify(|p| {
          if let Some(program) = p {
            program.run_continues = false;
            program.run_error = Some(e.to_string());
          }
        })
        .await
        .unwrap();

      return;
    }

    yield_now().await;
  }
}
