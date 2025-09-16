mod run_logs;

mod active_run;
mod active_run_compile;
mod active_run_next;
mod active_run_routes;
mod active_run_step;
mod active_run_step_continues;
mod active_run_step_next_detect_matrix;

use std::sync::LazyLock;

pub use active_run::*;
pub use active_run_next::*;
pub use active_run_step::*;

pub use run_logs::RunLog;

pub use active_run_routes::router;

use crate::WatchValue;

pub(super) static ACTIVE_RUN: LazyLock<WatchValue<Option<ActiveRun>>> =
  LazyLock::new(|| WatchValue::new(None));
