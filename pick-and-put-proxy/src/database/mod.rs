use feox_db::{FeoxDbError, Table};
use fjall::GarbageCollection;

pub(crate) mod comp_def;
pub(crate) mod feeder;
pub(crate) mod image_entry;
pub(crate) mod nozzle_def;
pub(crate) mod program_def;
pub(crate) mod tray;

pub use comp_def::*;
pub use feeder::*;
pub use image_entry::*;
pub use nozzle_def::*;
pub use program_def::*;
pub use tray::*;

pub fn gc_all() -> Result<(), FeoxDbError> {
  let table = Table::<ProgramDef>::new();
  table.gc()?;

  let table = Table::<Feeder>::new();
  table.gc()?;

  let table = Table::<ImageEntry>::new();
  table.gc()?;

  let table = Table::<CompDef>::new();
  table.gc()?;

  let table = Table::<Tray>::new();
  table.gc()?;

  let table = Table::<NozzleDef>::new();
  table.gc()?;

  Ok(())
}

pub fn router() -> ::qubit::Router<()> {
  ::qubit::Router::new()
    .nest("compDefs", comp_def::router())
    .nest("nozzleDefs", nozzle_def::router())
    .nest("programDefs", program_def::router())
    .nest("images", image_entry::router())
    .nest("trays", tray::router())
    .nest("feeders", feeder::router())
}
