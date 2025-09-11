pub use crate::camera::{CameraSide, px_to_mm};
pub use crate::head::initialize as head_initialize;

#[qubit::ts]
#[derive(Clone)]
pub struct RouteCtx {}

impl qubit::FromRequestExtensions<()> for RouteCtx {
  async fn from_request_extensions(
    _ctx: (),
    _extensions: qubit::Extensions,
  ) -> Result<Self, qubit::RpcError> {
    Ok(Self {})
  }
}

pub fn get_router() -> qubit::Router<()> {
  qubit::Router::new()
    .nest("activeProgram", crate::active_run::router())
    .nest("head", crate::head::router())
    .nest("nozzle", crate::nozzle::router())
    .nest("db", crate::database::router())
    .nest("camera", crate::camera::router())
    .nest("conveyor", crate::conveyor::router())
    .nest("feeder", crate::feeder::router())
    //
    // Routes we want in root.
    .handler(crate::position::routes::position_of)
    .handler(crate::run_logs::get_active_program_logs)
    .handler(crate::run_logs::sub_active_program_logs)
    .handler(crate::pickplace::routes::pickup)
    .handler(crate::pickplace::routes::placedown)
    .handler(crate::camera::routes::px_to_mm)
}
