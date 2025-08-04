pub use crate::camera::{CameraSide, px_to_mm};
pub use crate::head::initialize as head_initialize;
pub use crate::images::image_clean_temp;
pub use crate::nozzle::initialize as nozzle_initialize;

#[qubit::ts]
#[derive(Clone)]
pub struct RouteCtx {}

pub fn get_router() -> qubit::Router<RouteCtx> {
  qubit::Router::new()
    // Position routes
    .handler(crate::position::routes::position_of)
    // Head routes
    .handler(crate::head::routes::head_initialize)
    .handler(crate::head::routes::head_get_position)
    .handler(crate::head::routes::head_move_to_wait)
    .handler(crate::head::routes::head_subscribe_position)
    // Nozzle routes
    .handler(crate::nozzle::routes::nozzles_reset)
    .handler(crate::nozzle::routes::nozzles_initialize)
    .handler(crate::nozzle::routes::nozzle_action)
    .handler(crate::nozzle::routes::nozzle_move_to)
    .handler(crate::nozzle::routes::nozzle_rotate)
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
    // Database routes for components
    .handler(crate::database::components::routes::db_component_get)
    .handler(crate::database::components::routes::db_component_list_ids)
    .handler(crate::database::components::routes::db_component_put)
    .handler(crate::database::components::routes::db_component_remove)
    // Database routes for nozzles
    .handler(crate::database::attached_nozzles::routes::db_attached_nozzle_get)
    .handler(crate::database::attached_nozzles::routes::db_attached_nozzle_list_ids)
    .handler(crate::database::attached_nozzles::routes::db_attached_nozzle_put)
    .handler(crate::database::attached_nozzles::routes::db_attached_nozzle_remove)
    // Database routes for feeder params
    .handler(crate::database::feeder_params::routes::db_feeder_params_get)
    .handler(crate::database::feeder_params::routes::db_feeder_params_list_ids)
    .handler(crate::database::feeder_params::routes::db_feeder_params_put)
    .handler(crate::database::feeder_params::routes::db_feeder_params_remove)
    // Database routes for tray
    .handler(crate::database::tray::routes::db_tray_get)
    .handler(crate::database::tray::routes::db_tray_list_ids)
    .handler(crate::database::tray::routes::db_tray_put)
    .handler(crate::database::tray::routes::db_tray_remove)
    // Database routes for files
    .handler(crate::database::file::routes::db_file_get)
    .handler(crate::database::file::routes::db_file_list_ids)
    .handler(crate::database::file::routes::db_file_put)
    .handler(crate::database::file::routes::db_file_remove)
    // Database routes for programs
    .handler(crate::database::program::routes::db_program_get)
    .handler(crate::database::program::routes::db_program_list_ids)
    .handler(crate::database::program::routes::db_program_put)
    .handler(crate::database::program::routes::db_program_remove)
}
