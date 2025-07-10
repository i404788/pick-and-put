use crate::MaybeTag;
use crate::{PnpError, messages::Message, requests::Request};

pub fn serialize_request<T: Into<Request>>(cmd: T) -> Result<Vec<u8>, PnpError> {
  let request: MaybeTag<Request> = MaybeTag::untagged(cmd.into());

  let mut bytes = Vec::new();
  ciborium::into_writer(&request, &mut bytes).map_err(|e| PnpError::Serialize(e.to_string()))?;
  Ok(bytes)
}

pub fn serialize_request_tagged<T: Into<Request>>(cmd: T, tag: u32) -> Result<Vec<u8>, PnpError> {
  let request: MaybeTag<Request> = MaybeTag::tagged(tag, cmd.into());
  let mut bytes = Vec::new();
  ciborium::into_writer(&request, &mut bytes).map_err(|e| PnpError::Serialize(e.to_string()))?;
  Ok(bytes)
}

#[cfg(feature = "wasm")]
#[wasm_bindgen::prelude::wasm_bindgen(js_name = deserializeMessage)]
pub fn deserialize_message_js(bytes: &[u8]) -> Result<MaybeTag<Message>, String> {
  ciborium::from_reader(bytes).map_err(|e| e.to_string())
}
