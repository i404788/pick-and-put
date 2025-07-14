use futures_util::StreamExt;
use log::*;
use pick_and_put_lib::{MaybeTag, PnpError, requests::Request};
use pick_and_put_proxy::{
  SimpleUdp, SimpleWs, execute_command, movement_initialize, nozzle_initialize, set_public_path,
  tungstenite_utils::from_message, udp::UDP_SOCKETS,
};
use tokio::net::{TcpListener, TcpStream};

use tokio_tungstenite::accept_async;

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

async fn accept_connection(stream: TcpStream) {
  if let Err(e) = handle_connection(stream).await {
    error!("Error processing connection: {e:?}");
  }
}

async fn handle_connection(stream: TcpStream) -> Result<(), PnpError> {
  let mut ws_stream = accept_async(stream).await.expect("Failed to accept");

  while let Some(msg) = ws_stream.next().await {
    let bymses = msg.map_err(|e| PnpError::Tungstenite(e.to_string()))?;
    let command: MaybeTag<Request> = from_message(bymses)?;
    let mut ws = SimpleWs(&mut ws_stream);

    execute_command(&mut ws, &command).await?;
  }

  Ok(())
}

#[tokio::main]
async fn main() {
  use std::{collections::BTreeMap, sync::Arc};

  env_logger::init();

  let addr = "0.0.0.0:8000";
  let listener = TcpListener::bind(&addr).await.expect("Can't listen");
  info!("Listening on: {addr}");

  let mut map = BTreeMap::new();
  for port in RECV_PORTS.iter() {
    info!("Initializing socket on port {port}");
    let socket = SimpleUdp::new(*port).await;
    map.insert(*port, Arc::new(socket));
  }

  let _ = UDP_SOCKETS.set(map);

  set_public_path(env!("PUBLIC_PATH"));

  movement_initialize().await.unwrap();
  nozzle_initialize().await.unwrap();

  info!("Listening for WS");
  while let Ok((stream, _)) = listener.accept().await {
    let peer = stream
      .peer_addr()
      .expect("connected streams should have a peer address");

    info!("Peer address: {peer}");
    tokio::spawn(accept_connection(stream));
  }
}
