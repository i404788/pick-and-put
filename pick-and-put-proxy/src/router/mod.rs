mod camera;
mod conveyor;
mod database;
mod feeder;
mod head;
mod images;
mod nozzle;

pub use head::initialize as head_initialize;
pub use images::image_clean_temp;
pub use nozzle::initialize as nozzle_initialize;

#[qubit::ts]
#[derive(Clone)]
pub struct RouteCtx {}

pub fn get_router() -> qubit::Router<RouteCtx> {
  let router = qubit::Router::new()
    // Head routes
    .handler(head::routes::head_move_to_wait)
    .handler(head::routes::head_get_position)
    .handler(head::routes::head_subscribe_position)
    // Nozzle routes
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
    // Database routes for components
    .handler(database::components::routes::get_component)
    .handler(database::components::routes::list_component_ids)
    .handler(database::components::routes::put_component)
    .handler(database::components::routes::remove_component)
    // Database routes for nozzles
    .handler(database::nozzles::routes::get_nozzle)
    .handler(database::nozzles::routes::list_nozzle_ids)
    .handler(database::nozzles::routes::put_nozzle)
    .handler(database::nozzles::routes::remove_nozzle)
    // Database routes for feeder params
    .handler(database::feeder_params::routes::get_feeder_params)
    .handler(database::feeder_params::routes::list_feeder_params_ids)
    .handler(database::feeder_params::routes::put_feeder_params)
    .handler(database::feeder_params::routes::remove_feeder_params);

  let path = "../pick-and-put-app/src/bindings";
  router.write_bindings_to_dir(path);
  println!("Successfully write server type to `{path}`");

  router
}
