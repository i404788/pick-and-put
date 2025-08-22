use pick_and_put_proxy::get_router;

#[tokio::main]
async fn main() {
  // Create service and handle
  let router = get_router();

  let path = "../pick-and-put-app/src/bindings.ts";
  router
    .as_codegen()
    .write_type(path, qubit::TypeScript::new())
    .unwrap();

  log::info!("Successfully write server type to `{path}`");
}
