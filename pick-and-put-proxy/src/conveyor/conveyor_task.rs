use std::time::{Duration, Instant};

use protocol::neoden_k1830::conveyor::NeodenConveyorCommand;
use tokio::time::sleep;

const fn move_command(track_id: u8) -> NeodenConveyorCommand {
  NeodenConveyorCommand::Move {
    track_id,
    torque: 50,
    steps: 2000.0,
    speed: 300.0,
    accel: 3000.0,
  }
}

// static IS_READY: Mutex<Option<SetReadyTo>> = Mutex::const_new(None);
// static CYCLE: [SetReadyTo; 3] = [SetReadyTo::Unready, SetReadyTo::Ready, SetReadyTo::Busy];

// async fn set_is_ready(man: &ConveyorMan, to: SetReadyTo) {
//   let mut lock = IS_READY.lock().await;

//   let from = match *lock {
//     Some(state) => state,
//     None => {
//       for to in CYCLE {
//         _ = man.command(NeodenConveyorCommand::SetReady { to }).await;
//       }

//       _ = man
//         .command(NeodenConveyorCommand::SetReady {
//           to: SetReadyTo::Unready,
//         })
//         .await;

//       SetReadyTo::Unready
//     }
//   };

//   if from == to {
//     return;
//   }

//   let mut cursor = CYCLE.iter().position(|i| i == &from).unwrap();
//   let end = CYCLE.iter().position(|i| i == &to).unwrap();

//   loop {
//     cursor += 1;
//     cursor %= CYCLE.len();

//     _ = man
//       .command(NeodenConveyorCommand::SetReady { to: CYCLE[cursor] })
//       .await;

//     *lock = Some(to);
//     if cursor == end {
//       break;
//     }
//   }
// }

pub async fn conveyor_task() {
  const TIMEOUT: Duration = Duration::from_secs(5);

  loop {
    sleep(Duration::from_millis(200)).await;

    let man = super::get_conveyorman().await;
    macro_rules! execute {
      ($cmd: expr) => {
        match man.command($cmd).await {
          Ok(r) => r,
          Err(e) => {
            log::error!("Failed command: {e}");

            continue;
          }
        }
      };
    }

    let mut status = match super::conveyor_status().await {
      Ok(status) => status,
      Err(e) => {
        log::error!("Failed status conveyor: {e}");
        sleep(Duration::from_secs(750)).await;
        continue;
      }
    };

    if status.scanner_entrance && !status.scanner_raise {
      let started = Instant::now();
      execute!(move_command(0));

      loop {
        sleep(Duration::from_millis(50)).await;
        status = execute!(move_command(0)).into();

        if status.scanner_raise {
          break;
        }

        if started.elapsed() > TIMEOUT {
          log::warn!("Timeout reached entering PCB");
          break;
        }
      }

      execute!(NeodenConveyorCommand::MoveStop { track_id: 0 });
    }

    if status.scanner_exit && status.exit_ready {
      let instant = Instant::now();
      status = execute!(move_command(2)).into();
      loop {
        sleep(Duration::from_millis(50)).await;

        if !status.scanner_exit {
          break;
        }

        if instant.elapsed() > TIMEOUT {
          log::warn!("Timeout reached exiting PCB");
          break;
        }
      }

      execute!(NeodenConveyorCommand::MoveStop { track_id: 2 });
    }
  }
}
