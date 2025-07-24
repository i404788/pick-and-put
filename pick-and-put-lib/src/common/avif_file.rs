#[cfg(feature = "wasm")]
use wasm_bindgen::prelude::*;

const API_URL: &str = "192.168.3.168:3000/api/images";

#[derive(Debug, Clone, serde::Deserialize, serde::Serialize)]
#[cfg_attr(feature = "wasm", wasm_bindgen(getter_with_clone))]
pub struct WebpFile {
  #[cfg_attr(feature = "wasm", wasm_bindgen(skip))]
  pub file_ref: WebpFileRef,
}

impl WebpFile {
  pub fn new_bytes(bytes: Vec<u8>) -> Self {
    Self {
      file_ref: WebpFileRef::Bytes(bytes),
    }
  }

  pub async fn persist(id: String) {
    use wasm_bindgen::JsCast;
    use wasm_bindgen::prelude::*;
    use wasm_bindgen_futures::JsFuture;
    use web_sys::{Request, RequestInit, RequestMode, Response};

    let mut opts = RequestInit::new();
    opts.method("GET");
    opts.mode(RequestMode::Cors);

    let url = format!("https://api.github.com/repos/{}/branches/master", repo);

    let request = Request::new_with_str(&url)?;
    let window = web_sys::window().unwrap();
    let promise = window.fetch_with_str(API_URL);
    let resp = wasm_bindgen_futures::JsFuture::from(promise).await.unwrap();
  }
}

#[derive(Debug, Clone, serde::Deserialize, serde::Serialize)]
pub enum WebpFileRef {
  UploadedId(String),
  Bytes(Vec<u8>),
}
