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

pub fn router() -> ::qubit::Router<()> {
  ::qubit::Router::new()
    .nest("compDefs", comp_def::router())
    .nest("nozzleDefs", nozzle_def::router())
    .nest("programDefs", program_def::router())
    .nest("images", image_entry::router())
    .nest("trays", tray::router())
    .nest("feeders", feeder::router())
}
