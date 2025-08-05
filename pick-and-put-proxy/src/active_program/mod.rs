mod active_program_routes;
mod active_program_step;
mod active_program_struct;
mod compile_program;
mod program_step;

pub use active_program_struct::*;
pub use program_step::*;
use tokio::sync::RwLock;

use crate::SubscribableValue;

pub mod routes {
  pub use super::active_program_routes::*;
}

pub(super) static ACTIVE_PROGRAM: SubscribableValue<Option<ActiveProgram>> =
  SubscribableValue::new(None);
