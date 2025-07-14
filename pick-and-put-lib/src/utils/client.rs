use crate::{PnpError, requests::Request};

pub fn serialize_request<T: Into<Request>>(cmd: T) -> Result<Vec<u8>, PnpError> {
  let req = cmd.into();

  let mut bytes = Vec::new();
  ciborium::into_writer(&req, &mut bytes).map_err(|e| PnpError::Serialize(e.to_string()))?;
  Ok(bytes)
}

pub fn serialize_request_tagged<T: Into<Request>>(cmd: T, tag: u32) -> Result<Vec<u8>, PnpError> {
  let req = cmd.into().with_tag(tag);

  let mut bytes = Vec::new();
  ciborium::into_writer(&req, &mut bytes).map_err(|e| PnpError::Serialize(e.to_string()))?;
  Ok(bytes)
}

#[cfg(feature = "wasm")]
#[wasm_bindgen::prelude::wasm_bindgen(js_name = deserializeMessage)]
pub fn deserialize_message_js(bytes: &[u8]) -> Result<crate::messages::Message, String> {
  ciborium::from_reader(bytes).map_err(|e| e.to_string())
}
