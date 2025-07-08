use crate::{PnpError, messages::Message, requests::Request};

pub fn serialize_request<T: Into<Request>>(command: T) -> Result<Vec<u8>, PnpError> {
  let request: Request = command.into();
  let mut bytes = Vec::new();
  ciborium::into_writer(&request, &mut bytes).map_err(|e| PnpError::Serialize(e.to_string()))?;
  Ok(bytes)
}

pub fn deserialize_message(bytes: &[u8]) -> Result<Message, PnpError> {
  ciborium::from_reader(bytes).map_err(|e| PnpError::Deserialize(e.to_string()))
}
