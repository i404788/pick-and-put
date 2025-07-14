use std::{cell::OnceCell, fs, path::PathBuf};

#[cfg(feature = "wasm")]
use wasm_bindgen::prelude::*;

const PUBLIC_PATH: OnceCell<PathBuf> = OnceCell::new();

pub fn set_public_path(path: String) {
  PUBLIC_PATH
    .set(path.into())
    .expect("Public path can only be set once");
}

#[derive(Default, Debug, Clone, serde::Deserialize, serde::Serialize)]
#[cfg_attr(feature = "wasm", wasm_bindgen(getter_with_clone))]
pub struct PngFile {
  pub id: String,

  /// Path on the server.
  /// This will be the same for both the Proxy and App server.
  ///
  /// Preferably, inside the `public/` server directory.
  /// So that it can be served to the client.
  absolute_path: String,
}

impl PngFile {
  pub fn create(id: impl Into<String>, data: &[u8]) -> Result<Self, String> {
    let id = id.into();

    let mut path = PUBLIC_PATH.get().ok_or("Public path is not set")?.clone();
    path.set_file_name(&id);
    path.set_extension("png");

    fs::write(&path, data).map_err(|e| e.to_string())?;

    Ok(Self {
      id,
      absolute_path: path.to_string_lossy().into(),
    })
  }

  pub fn from_absolute_path(absolute_path: String) -> Self {
    let id = PathBuf::from(&absolute_path)
      .file_name()
      .and_then(|s| s.to_str())
      .unwrap_or_default()
      .to_string();

    Self { id, absolute_path }
  }
}
