use std::time::Duration;

use protocol::neoden_k1830::conveyor::{NeodenConveyorCommand, SetReadyTo};
use tokio::time::sleep;

use crate::conveyor::ConveyorMoveArgs;

pub async fn conveyor_task() {
  let mut entrance_state: Option<SetReadyTo> = None;

  loop {
    sleep(Duration::from_millis(750)).await;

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

    let status = match super::conveyor_status().await {
      Ok(status) => status,
      Err(e) => {
        log::error!("Failed status conveyor: {e}");
        sleep(Duration::from_secs(750)).await;
        continue;
      }
    };

    if status.scanner_entrance {
      loop {
        execute!(ConveyorMoveArgs::new(1.0).get_command(0));
        man.wait_until_idle().await;
      }
    }

    use NeodenConveyorCommand::SetReady;

    let to_status = match status.scanner_raise {
      true => SetReadyTo::Unready,
      false => SetReadyTo::Ready,
    };

    if entrance_state != Some(to_status) {
      execute!(SetReady { to: to_status });
      entrance_state = Some(to_status);
    }

    if status.scanner_exit && status.exit_ready {
      execute!(ConveyorMoveArgs::new(100.0).get_command(0));
    }
  }
}
