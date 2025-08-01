mod camera;
mod conveyor;
mod database;
mod feeder;
mod head;
mod images;
mod nozzle;
mod pickplace;
mod position;

pub use camera::{CameraSide, px_to_mm};
pub use head::initialize as head_initialize;
pub use images::image_clean_temp;
pub use nozzle::initialize as nozzle_initialize;

#[qubit::ts]
#[derive(Clone)]
pub struct RouteCtx {}

pub fn get_router() -> qubit::Router<RouteCtx> {
  qubit::Router::new()
    // Position routes
    .handler(position::routes::position_of)
    // Head routes
    .handler(head::routes::head_initialize)
    .handler(head::routes::head_get_position)
    .handler(head::routes::head_move_to_wait)
    .handler(head::routes::head_subscribe_position)
    // Nozzle routes
    .handler(nozzle::routes::nozzles_reset)
    .handler(nozzle::routes::nozzles_initialize)
    .handler(nozzle::routes::nozzle_action)
    .handler(nozzle::routes::nozzle_move_to)
    .handler(nozzle::routes::nozzle_rotate)
    // Camera routes
    .handler(camera::routes::camera_capture)
    .handler(camera::routes::camera_capture_nozzle)
    .handler(camera::routes::camera_capture_all_nozzles)
    // Conveyor routes
    .handler(conveyor::routes::conveyor_move)
    .handler(conveyor::routes::conveyor_action)
    .handler(conveyor::routes::conveyor_set_track_size)
    // Image routes
    .handler(images::routes::image_get_webp)
    // Feeder routes
    .handler(feeder::routes::feeder_action)
    // Placement routes
    .handler(pickplace::routes::pickup)
    .handler(pickplace::routes::placedown)
    // Database routes for components
    .handler(database::components::routes::db_component_get)
    .handler(database::components::routes::db_component_list_ids)
    .handler(database::components::routes::db_component_put)
    .handler(database::components::routes::db_component_remove)
    // Database routes for nozzles
    .handler(database::attached_nozzles::routes::db_attached_nozzle_get)
    .handler(database::attached_nozzles::routes::db_attached_nozzle_list_ids)
    .handler(database::attached_nozzles::routes::db_attached_nozzle_put)
    .handler(database::attached_nozzles::routes::db_attached_nozzle_remove)
    // Database routes for feeder params
    .handler(database::feeder_params::routes::db_feeder_params_get)
    .handler(database::feeder_params::routes::db_feeder_params_list_ids)
    .handler(database::feeder_params::routes::db_feeder_params_put)
    .handler(database::feeder_params::routes::db_feeder_params_remove)
    // Database routes for tray
    .handler(database::tray::routes::db_tray_get)
    .handler(database::tray::routes::db_tray_list_ids)
    .handler(database::tray::routes::db_tray_put)
    .handler(database::tray::routes::db_tray_remove)
    // Database routes for files
    .handler(database::file::routes::db_file_get)
    .handler(database::file::routes::db_file_list_ids)
    .handler(database::file::routes::db_file_put)
    .handler(database::file::routes::db_file_remove)
    // Database routes for programs
    .handler(database::program::routes::db_program_get)
    .handler(database::program::routes::db_program_list_ids)
    .handler(database::program::routes::db_program_put)
    .handler(database::program::routes::db_program_remove)
}
