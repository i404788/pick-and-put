use pick_and_put_proxy::get_router;

#[tokio::main]
async fn main() {
  // Create service and handle
  let router = get_router();

  let path = "../pick-and-put-app/src/bindings";
  router.write_bindings_to_dir(path);

  log::info!("Successfully write server type to `{path}`");
}
