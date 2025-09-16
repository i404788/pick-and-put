use std::{fs, path::Path};

use axum::routing::{get, post};
use log::*;
use pick_and_put_proxy::{axum_file_handler, get_router, stream_mjpeg};
use tokio::net::TcpListener;
use tower_http::{cors::CorsLayer, services::ServeDir};

use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(version, about, long_about = None)]
struct Cli {
  /// Turn debugging information on
  #[arg(short, long, action = clap::ArgAction::Count)]
  debug: u8,

  #[command(subcommand)]
  command: Commands,
}

#[derive(Subcommand)]
enum Commands {
  /// Run proxy server
  Run {
    /// Skip init
    #[arg(short, long, default_value_t = true)]
    no_init: bool,

    /// If initializing, force re-init head
    #[arg(short, long, default_value_t = false)]
    init_head: bool,
  },

  /// Generate typescript bindings
  Bindings {
    /// The output path
    #[arg(short, long, default_value = "../pick-and-put-app/src/bindings.ts")]
    path: String,
  },

  /// does testing things
  DumpDatabase {
    /// lists values
    #[arg(short, long)]
    list: bool,
  },
}

async fn run_proxy(init_head: bool, no_init: bool) {
  if !no_init {
    info!("Initializing nozzles");
    let nozzleman = pick_and_put_proxy::nozzle::get_nozzleman().await;
    nozzleman.reset().await.unwrap();

    info!("Initializing head");
    pick_and_put_proxy::head_initialize(init_head)
      .await
      .unwrap();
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

macro_rules! dump_to {
  ($t: tt, $dir: expr) => {
    let records = $t::db_get_all().unwrap();
    let records: Vec<_> = records.into_iter().map(|v| (v.id, v)).collect();
    let file = std::fs::File::create($dir.join($t::PARTITION)).expect("Could not create file!");
    serde_json::to_writer(file, &records).unwrap();
  };
}

#[tokio::main]
async fn main() {
  env_logger::init();

  let cli = Cli::parse();

  match &cli.command {
    Commands::Run { init_head, no_init } => {
      run_proxy(*init_head, *no_init).await;
    }
    Commands::DumpDatabase { list } => {
      use pick_and_put_proxy::database::*;
      let path = Path::new("./dump/").to_path_buf();
      if !path.exists() {
        fs::create_dir(&path).unwrap();
      }

      dump_to!(Tray, path);
      dump_to!(NozzleDef, path);
      dump_to!(ProgramDef, path);
      dump_to!(ImageEntry, path);
      dump_to!(CompDef, path);

      println!("Database dumped to {path:?}");
    }
    Commands::Bindings { path } => {
      let router = get_router();
      router
        .as_codegen()
        .write_type(path, qubit::TypeScript::new())
        .unwrap();

      log::info!("Successfully write server type to `{path}`");
    }
  }
}
