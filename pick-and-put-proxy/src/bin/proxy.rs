use std::{env::args, fs};

use axum::routing::post;
use log::*;
use pick_and_put_proxy::{
  RouteCtx, axum_file_handler, get_router,
  udp::{SimpleUdp, UDP_SOCKETS},
};
use tokio::net::TcpListener;
use tower_http::{cors::CorsLayer, services::ServeDir};

const RECV_PORTS: [u16; 9] = [
  8031, // Head interface
  8032, // X/Y motion control
  8033, // Feeder Front (1-33)
  8034, // Feeder Back (34-66)
  8035, // Track control
  8040, // 8140, // Left camera
  8041, // 8141, // Right camera
  8042, // 8142, // Front IC camera
  8043, // 8143, // Back IC camera
];

#[tokio::main]
async fn main() {
  use std::{collections::BTreeMap, sync::Arc};

  env_logger::init();

  let mut map = BTreeMap::new();
  for port in RECV_PORTS.iter() {
    info!("Initializing socket on port {port}");
    let socket = SimpleUdp::new(*port).await;
    map.insert(*port, Arc::new(socket));
  }

  let _ = UDP_SOCKETS.set(map);

  info!("Initializing nozzles");
  pick_and_put_proxy::nozzle_initialize().await.unwrap();

  info!("Initializing head");
  let force = args().any(|a| a.contains("--init"));
  pick_and_put_proxy::head_initialize(force).await.unwrap();

  info!("Cleaning images");
  pick_and_put_proxy::clean_temp_images().unwrap();

  fs::create_dir_all("uploads/images/").unwrap();

  // Create service and handle
  let (qubit_service, qubit_handle) = get_router().as_rpc(RouteCtx {}).into_service();

  let cors = CorsLayer::new()
    .allow_methods(tower_http::cors::Any)
    .allow_headers(tower_http::cors::Any)
    .allow_origin(tower_http::cors::Any);

  // Nest into an Axum rouer
  let axum_router = axum::Router::<()>::new()
    .nest_service("/rpc", qubit_service)
    .nest_service("/files", ServeDir::new(axum_file_handler::PATH))
    .route("/upload/{path}", post(axum_file_handler::save_request_body))
    .layer(cors);

  // Start a Hyper server
  println!("Listening at 0.0.0.0:9944");
  axum::serve(
    TcpListener::bind("0.0.0.0:9944").await.unwrap(),
    axum_router,
  )
  .await
  .unwrap();

  // Shutdown Qubit
  qubit_handle.stop().unwrap();
}
