use pick_and_put_lib::PnpError;
use serde::de::DeserializeOwned;
use tokio_tungstenite::tungstenite::Message as TungsteniteMessage;

pub fn into_message(command: &impl serde::Serialize) -> Result<TungsteniteMessage, PnpError> {
  let mut bytes = Vec::new();
  ciborium::into_writer(&command, &mut bytes).map_err(|e| PnpError::Serialize(e.to_string()))?;

  Ok(TungsteniteMessage::binary(bytes))
}

pub fn from_message<T: DeserializeOwned>(message: TungsteniteMessage) -> Result<T, PnpError> {
  let bytes = message.into_data();
  ciborium::from_reader(&bytes[..]).map_err(|e| PnpError::Deserialize(e.to_string()))
}
