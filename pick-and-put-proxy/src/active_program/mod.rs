mod active_program_routes;
mod active_program_step_once;
mod active_program_struct;
mod compile_program;
mod program_step;

pub use active_program_step_once::active_program_step_once;
pub use active_program_struct::*;
pub use program_step::*;

use crate::SubscribableValue;
pub use active_program_routes::router;

pub(super) static ACTIVE_PROGRAM: SubscribableValue<Option<ActiveProgram>> =
  SubscribableValue::new(None);
