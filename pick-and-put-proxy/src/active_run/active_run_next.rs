use std::time::Duration;

use protocol::neoden_k1830::conveyor::NeodenConveyorCommand;

use crate::{
  PnpError,
  active_run::{ActiveRun, ActiveRunContinues, StepCache},
  conveyor::get_conveyorman,
};

#[derive(Default, Debug, Clone, serde::Deserialize, serde::Serialize)]
#[serde(tag = "type")]
#[qubit::ts]
pub enum ActiveRunNext {
  #[default]
  Initialize,

  ConveyerMove,
  RealignCurrent,

  DetectMatrix,

  Step {
    step: usize,
    ttl: Option<usize>,
  },

  /// Confirm the just placed component.
  /// This happens when the previous step is a PlaceDown step and the component has never been placed before.
  ConfirmPlacedComponent {
    /// The component definition ID that was placed.
    #[ts(as = "String")]
    comp_def_id: ulid::Ulid,
    /// Which step it was that placed the component.
    placedown_step: usize,
    /// Wether this step was interrupting a continuous run.
    run_continues: ActiveRunContinues,
  },

  /// Retries a slice of the steps.
  /// This will happen after NozzlesScan when one or more nozzles failed to detect the component.
  /// The `return_to` most likely points to the NozzlesScan step itself so the scan can be repeated.
  RetrySteps {
    steps: Vec<usize>,
    return_to: usize,
    ttl: usize,
  },
}

/// Advances the active run to the next step.
pub async fn active_run_next(cache: &StepCache) -> crate::Result<()> {
  let mut lock = super::ACTIVE_RUN.write().await;
  let active = lock.as_mut().ok_or(crate::PnpError::NoActiveRun)?;
  let next = run_next(active, cache).await?;
  active.next = next;

  Ok(())
}

async fn run_next(active: &mut ActiveRun, cache: &StepCache) -> crate::Result<ActiveRunNext> {
  let (pcb_width, pcb_height) = active.board_size_transformed();

  let next_action = match active.next {
    ActiveRunNext::Initialize => {
      // FIXME: seems like there might be a deadlock here or in to continuous
      crate::conveyor::conveyor_action(&crate::conveyor::ConveyorAction::Unblock).await?;
      crate::conveyor::conveyor_action(&crate::conveyor::ConveyorAction::Lower).await?;

      crate::conveyor::conveyor_set_track_size(pcb_height as f32 + 0.05, true).await?;

      let nozzleman = crate::nozzle::get_nozzleman().await;
      nozzleman.reset().await?;

      crate::head::initialize(false).await?;

      ActiveRunNext::ConveyerMove
    }

    ActiveRunNext::ConveyerMove => {
      let conveyorman = get_conveyorman().await;

      tokio::time::timeout(
        Duration::from_secs(5),
        conveyorman.load_pcb(pcb_width as f32),
      )
      .await
      .map_err(|_| crate::PnpError::UnexpectedError("Timeout loading pcb".to_string()))??;

      active.matrix_pcb = None;

      ActiveRunNext::DetectMatrix
    }
    ActiveRunNext::RealignCurrent => {
      let conveyorman = get_conveyorman().await;

      conveyorman
        .command(NeodenConveyorCommand::SetClamp { pressure: 0. })
        .await?;

      // FIXME: we don't know how to go back
      // move_and_wait(&[1, 2], &ConveyorMoveArgs::new_step(-50, 1.0)).await?;

      conveyorman
        .command(NeodenConveyorCommand::SetBlock {
          state: protocol::neoden_k1830::conveyor::BlockState::Block,
        })
        .await?;

      conveyorman.move_track(1, 50.).await?;
      conveyorman.move_track(2, 50.).await?;
      // conveyorman.command(NeodenConveyorCommand::Move { tack_id: 1, torque: , steps: (), speed: (), accel: () })
      conveyorman.wait_until_idle().await?;

      conveyorman
        .command(NeodenConveyorCommand::SetBlock {
          state: protocol::neoden_k1830::conveyor::BlockState::Unblock,
        })
        .await?;
      // conveyor_action(&Action::Raise).await?;

      active.matrix_pcb = None;

      ActiveRunNext::DetectMatrix
    }

    ActiveRunNext::DetectMatrix => {
      use super::active_run_step_next_detect_matrix::step_detect_matrix;

      step_detect_matrix(active).await?;
      ActiveRunNext::Step { step: 0, ttl: None }
    }

    ActiveRunNext::RetrySteps {
      ref steps,
      return_to,
      ttl,
    } => {
      if ttl == 0 {
        Err(PnpError::UnexpectedError(format!(
          "Max retries reached for steps {:?}",
          steps
        )))?;
      }

      let next_ttl = ttl.saturating_sub(1);
      let mut steps = steps.clone();
      let _ignore = run_certain_step(active, cache, steps.pop().unwrap(), next_ttl).await?;

      if steps.is_empty() {
        // If this was the last step, we will return to the step that called us.
        ActiveRunNext::Step {
          step: return_to,
          ttl: Some(next_ttl),
        }
      } else {
        // If there are more steps to retry, we will retry the next one.
        ActiveRunNext::RetrySteps {
          steps,
          return_to,
          ttl,
        }
      }
    }

    ActiveRunNext::Step { step, ttl } => {
      run_certain_step(active, cache, step, ttl.unwrap_or(3)).await?
    }

    ActiveRunNext::ConfirmPlacedComponent { placedown_step, .. } => {
      if placedown_step + 1 < active.steps.len() {
        ActiveRunNext::Step {
          step: placedown_step + 1,
          ttl: None,
        }
      } else {
        ActiveRunNext::ConveyerMove
      }
    }
  };

  if let ActiveRunNext::ConveyerMove = next_action {
    // Unload current PCB
    let conveyorman = get_conveyorman().await;

    tokio::time::timeout(
      Duration::from_secs(5),
      conveyorman.clear_pcb(pcb_width as f32),
    )
    .await
    .map_err(|_| crate::PnpError::UnexpectedError("Timeout unloading pcb".to_string()))??;
  }

  Ok(next_action)
}

async fn run_certain_step(
  active: &mut super::ActiveRun,
  cache: &StepCache,
  index: usize,
  ttl: usize,
) -> crate::Result<ActiveRunNext> {
  let Some(step) = active.steps.get(index).cloned() else {
    return Err(crate::PnpError::UnexpectedError(format!(
      "No step at index {index}"
    )));
  };

  Ok(
    step
      .run(active, cache, index, ttl)
      .await?
      .unwrap_or_else(|| {
        if index + 1 < active.steps.len() {
          ActiveRunNext::Step {
            step: index + 1,
            ttl: None,
          }
        } else {
          ActiveRunNext::ConveyerMove
        }
      }),
  )
}
