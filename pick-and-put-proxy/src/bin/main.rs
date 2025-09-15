use std::{
  fs,
  path::{Path, PathBuf},
};

use axum::routing::{get, post};
use feox_db::{DatabaseModel, Table};
use log::*;
use pick_and_put_proxy::{
  axum_file_handler,
  database::Feeder,
  get_router,
  math::{Quaternion, Transform, Vec3},
  stream_mjpeg,
};
use serde::{Serialize, de::DeserializeOwned};
use tokio::net::TcpListener;
use tower_http::{cors::CorsLayer, services::ServeDir};

use clap::{Parser, Subcommand};
use log::*;
use ulid::Ulid;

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

  /// Dump database to directory
  DumpDatabase {
    /// Output directory
    #[arg(id = "output")]
    output: PathBuf,
  },

  /// Restore database from directory
  RestoreDatabase {
    // Clear databases that are imported
    #[arg(short, long)]
    clear: bool,

    /// Dumped directory input
    #[arg(id = "input")]
    input: PathBuf,
  },
}

fn preload_db() {
  let feeder_table = Table::<Feeder>::new();
  if feeder_table.is_empty().unwrap() {
    for feeder_id in 1..=17 {
      let feeder = Feeder::new(
        feeder_id,
        "Front".to_string(),
        Vec3::new(-70. + 21. * (feeder_id - 1) as f32, 13.6, 0.),
        0.,
      );
      feeder_table.set_one(feeder.id, &feeder).unwrap();
    }

    for feeder_id in 18..=33 {
      let feeder = Feeder::new(
        feeder_id,
        "Front".to_string(),
        Vec3::new(370.64 + 21. * (feeder_id - 18) as f32, 12.6, 0.),
        0.,
      );
      feeder_table.set_one(feeder.id, &feeder).unwrap();
    }

    for feeder_id in 34..=50 {
      let feeder = Feeder::new(
        feeder_id,
        "Back".to_string(),
        Vec3::new(-67.64 + 21. * (feeder_id - 34) as f32, 510., 0.),
        std::f32::consts::PI,
      );
      feeder_table.set_one(feeder.id, &feeder).unwrap();
    }

    for feeder_id in 51..=66 {
      let feeder = Feeder::new(
        feeder_id,
        "Back".to_string(),
        Vec3::new(373.26 + 21. * (feeder_id - 51) as f32, 509.24, 0.),
        std::f32::consts::PI,
      );
      feeder_table.set_one(feeder.id, &feeder).unwrap();
    }
  }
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
  pick_and_put_proxy::database::clean_temp_images().unwrap();
  preload_db();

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

// TODO: convert to facet-json?
pub fn dump_to<T: DatabaseModel + Serialize>(dir: &Path) {
  let table = feox_db::Table::<T>::new();
  if table.is_empty().unwrap() {
    println!("table {} empty, skipping", T::partition());
    return;
  }
  let dump: Vec<_> = table
    .iter()
    .map(|v| {
      println!("Key {:?}", v.key);
      (
        ulid::Ulid::try_from(v.key.clone()).unwrap(),
        v.unarchived().unwrap(),
      )
    })
    .collect();
  let partition = <T as feox_db::DatabaseModel>::partition();
  let file =
    std::fs::File::create(dir.join(format!("{}.json", partition))).expect("Could not create file!");
  println!("Dumped {}", partition);
  serde_json::to_writer(file, &dump).unwrap();
}

// #[derive(serde::Deserialize)]
// pub struct UlidEntry<T>(
//   #[serde(with = "ulid::serde::ulid_as_uuid")] pub ulid::Ulid,
//   pub T,
// );

pub fn restore_from<T: DatabaseModel + DeserializeOwned>(dir: &Path, clear: bool) {
  let table = feox_db::Table::<T>::new();
  let partition = <T as feox_db::DatabaseModel>::partition();

  let file_path = dir.join(format!("{}.json", partition));
  if !file_path.exists() {
    println!("{:?} doesn't exist, skipping", file_path);
    return;
  }

  println!("Restoring path: {file_path:?}");
  let file = std::fs::File::open(file_path).expect("Could not create file!");

  let data: Vec<(Ulid, T)> = serde_json::from_reader(file).unwrap();
  let data_len = data.len();

  if clear {
    let table = table
      .clear(Some(data.into_iter().map(|v| (v.0, v.1))))
      .unwrap();
    println!("Approx len: {}", table.approx_len());
  } else {
    for entry in &data {
      table.set_one(entry.0, &entry.1).unwrap();
    }
  }

  println!("Restored {partition}, {} records", data_len);
}

#[tokio::main]
async fn main() {
  env_logger::init();
  feox_db::init(&feox_db::DbConfig {
    path: "./data/".to_string(),
  });

  let cli = Cli::parse();

  match &cli.command {
    Commands::Run { init_head, no_init } => {
      run_proxy(*init_head, *no_init).await;
    }
    Commands::DumpDatabase { output } => {
      use pick_and_put_proxy::database::*;
      if !output.exists() {
        fs::create_dir(&output).unwrap();
      }

      // TODO: option for msgpack format
      dump_to::<Tray>(output);
      dump_to::<NozzleDef>(output);
      dump_to::<ProgramDef>(output);
      dump_to::<ImageEntry>(output);
      dump_to::<CompDef>(output);

      println!("Database dumped to {output:?}");
    }
    Commands::RestoreDatabase { clear, input } => {
      use pick_and_put_proxy::database::*;
      restore_from::<Tray>(input, *clear);
      restore_from::<NozzleDef>(input, *clear);
      restore_from::<ProgramDef>(input, *clear);
      restore_from::<ImageEntry>(input, *clear);
      restore_from::<CompDef>(input, *clear);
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
