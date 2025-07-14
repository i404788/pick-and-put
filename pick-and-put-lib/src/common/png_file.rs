#[cfg(feature = "wasm")]
use wasm_bindgen::prelude::*;

#[derive(Default, Debug, Clone, serde::Deserialize, serde::Serialize)]
#[cfg_attr(feature = "wasm", wasm_bindgen(getter_with_clone))]
pub struct PngFile {
  pub id: String,

  /// Path on the server.
  /// This will be the same for both the Proxy and App server.
  ///
  /// Preferably, inside the `public/` server directory.
  /// So that it can be served to the client.
  pub absolute_path: String,
}

#[cfg_attr(feature = "wasm", wasm_bindgen)]
impl PngFile {
  #[cfg_attr(feature = "wasm", wasm_bindgen(getter))]
  pub fn public_path(&self) -> String {
    self
      .absolute_path
      .split("/public/")
      .nth(1)
      .unwrap()
      .to_string()
  }
}
