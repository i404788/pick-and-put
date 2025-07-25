use log::*;
use pick_and_put_proxy::{
  RouteCtx, get_router,
  udp::{SimpleUdp, UDP_SOCKETS},
};
use tokio::net::TcpListener;

const RECV_PORTS: [u16; 13] = [
  8031, // Head interface
  8032, // X/Y motion control
  8033, // Feeder Front (1-33)
  8034, // Feeder Back (34-66)
  8035, // Track control
  8040, 8140, // Left camera
  8041, 8141, // Right camera
  8042, 8142, // Front IC camera
  8043, 8143, // Back IC camera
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

  // nozzle_initialize().await.unwrap();
  // movement_initialize().await.unwrap();

  // Create service and handle
  let (qubit_service, qubit_handle) = get_router().to_service(RouteCtx {});

  // Nest into an Axum rouer
  let axum_router = axum::Router::<()>::new().nest_service("/rpc", qubit_service);

  // Start a Hyper server
  println!("Listening at 127.0.0.1:9944");
  axum::serve(
    TcpListener::bind("0.0.0.0:9944").await.unwrap(),
    axum_router,
  )
  .await
  .unwrap();

  // Shutdown Qubit
  qubit_handle.stop().unwrap();
}
