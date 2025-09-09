mod active_program_routes;
mod active_program_run_contiues;
mod active_program_step_once;
mod active_program_struct;
mod compile_program;
mod program_step;

use std::sync::LazyLock;

pub use active_program_step_once::active_program_step_once;
pub use active_program_struct::*;
pub use program_step::*;

pub use active_program_routes::router;

use crate::WatchValue;

pub(super) static ACTIVE_PROGRAM: LazyLock<WatchValue<Option<ActiveProgram>>> =
  LazyLock::new(|| WatchValue::new(None));
