use std::{convert::Infallible, env::args, fs};

use axum::{
  body::Body,
  response::{IntoResponse, Sse, sse::KeepAlive},
  routing::{get, post},
};
use futures::{StreamExt, stream};
use image::codecs::jpeg::JpegEncoder;
use log::*;
use pick_and_put_proxy::{
  CameraSide, RouteCtx, axum_file_handler, get_router, stream_mjpeg,
  udp::{SimpleUdp, UDP_SOCKETS},
};
use tokio::net::TcpListener;
use tower_http::{cors::CorsLayer, services::ServeDir};

#[tokio::main]
async fn main() {
  env_logger::init();

  if !args().any(|a| a.contains("--no-init")) {
    info!("Initializing nozzles");
    let nozzleman = pick_and_put_proxy::nozzle::get_nozzleman().await;
    nozzleman.reset().await.unwrap();

    info!("Initializing head");
    let force = args().any(|a| a.contains("--init"));
    pick_and_put_proxy::head_initialize(force).await.unwrap();
  }

  info!("Cleaning images");
  pick_and_put_proxy::clean_temp_images().unwrap();

  fs::create_dir_all("uploads/images/").unwrap();

  // Create service and handle
  let (qubit_service, qubit_handle) = get_router().as_rpc(()).into_service();

  let cors = CorsLayer::new()
    .allow_methods(tower_http::cors::Any)
    .allow_headers(tower_http::cors::Any)
    .allow_origin(tower_http::cors::Any);

  // Nest into an Axum rouer
  let axum_router = axum::Router::<()>::new()
    .nest_service("/rpc", qubit_service)
    .nest_service("/files", ServeDir::new(axum_file_handler::PATH))
    .route("/mjpeg/{side}", get(stream_mjpeg))
    .route(
      "/healthz/runtime",
      get(|| async {
        use tokio::runtime::Handle;
        let metrics = Handle::current().metrics();

        axum::Json(serde_json::json!({ "tasks": metrics.num_alive_tasks(), "workers": metrics.num_workers()  }))
      }),
    )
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
