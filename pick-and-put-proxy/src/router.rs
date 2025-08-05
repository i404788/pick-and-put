pub use crate::camera::{CameraSide, px_to_mm};
pub use crate::head::initialize as head_initialize;
pub use crate::images::image_clean_temp;
pub use crate::nozzle::initialize as nozzle_initialize;

#[qubit::ts]
#[derive(Clone)]
pub struct RouteCtx {}

pub fn get_router() -> qubit::Router<RouteCtx> {
  qubit::Router::new()
    .nest("programs", crate::active_program::router())
    .nest("head", crate::head::router())
    .nest("nozzle", crate::nozzle::router())
    .nest("database", crate::database::router())
    // Position routes
    .handler(crate::position::routes::position_of)
    // Camera routes
    .handler(crate::camera::routes::camera_capture)
    .handler(crate::camera::routes::camera_capture_nozzle)
    .handler(crate::camera::routes::camera_capture_all_nozzles)
    // Conveyor routes
    .handler(crate::conveyor::routes::conveyor_move)
    .handler(crate::conveyor::routes::conveyor_action)
    .handler(crate::conveyor::routes::conveyor_set_track_size)
    // Image routes
    .handler(crate::images::routes::image_get_webp)
    // Feeder routes
    .handler(crate::feeder::routes::feeder_action)
    // Placement routes
    .handler(crate::pickplace::routes::pickup)
    .handler(crate::pickplace::routes::placedown)
}
