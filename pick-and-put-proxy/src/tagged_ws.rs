use futures_util::{SinkExt, StreamExt};
use tokio::net::TcpStream;
use tokio_tungstenite::{MaybeTlsStream, WebSocketStream, connect_async, tungstenite};

use pick_and_put_lib::{
  MaybeTag, PnpError, messages::Message, requests::Request, utils::serialize_request_tagged,
};

pub struct TagFilteredWs {
  pub tag: u32,
  pub counter: u32,
  pub ws: WebSocketStream<MaybeTlsStream<TcpStream>>,
}

impl TagFilteredWs {
  pub async fn new(tag: u32, uri: &str) -> Result<Self, PnpError> {
    let (ws, _) = connect_async(uri)
      .await
      .map_err(|e| PnpError::Tungstenite(e.to_string()))?;

    Ok(Self {
      tag,
      ws,
      counter: 0,
    })
  }

  pub fn tag(&self) -> u32 {
    self.tag
  }

  pub async fn send_ignore(&mut self, request: impl Into<Request>) -> Result<(), PnpError> {
    let serialized = serialize_request_tagged(request, self.tag)?;

    self
      .ws
      .send(tungstenite::Message::Binary(serialized.into()))
      .await
      .map_err(|e| PnpError::Tungstenite(e.to_string()))?;

    Ok(())
  }

  pub async fn send_recv(&mut self, request: impl Into<Request>) -> Result<Message, PnpError> {
    let unique_tag = self.tag.wrapping_mul(self.counter);
    self.counter = self.counter.wrapping_add(1);

    let serialized = serialize_request_tagged(request, unique_tag)?;

    self
      .ws
      .send(tungstenite::Message::Binary(serialized.into()))
      .await
      .map_err(|e| PnpError::Tungstenite(e.to_string()))?;

    self.next_tagged(unique_tag).await
  }

  pub async fn next_any(&mut self) -> Result<MaybeTag<Message>, PnpError> {
    let resp = self
      .ws
      .next()
      .await
      .ok_or(PnpError::Tungstenite("WebSocket closed".to_string()))?
      .map_err(|e| PnpError::Tungstenite(e.to_string()))?;

    let data = &resp.into_data();
    let msg = ciborium::from_reader(&data[..])
      .map_err(|e| e.to_string())
      .map_err(|e| PnpError::Deserialize(e.to_string()))?;

    // if msg.inner().is_error() {
    //   let Message::Errored(e) = msg.into_inner() else {
    //     unreachable!("we are sure this is an error message");
    //   };

    //   return Err(e);
    // }

    Ok(msg)
  }

  pub async fn next_tagged(&mut self, tag: u32) -> Result<Message, PnpError> {
    loop {
      let msg = self.next_any().await?;

      if msg.is_tagged_with(tag) {
        return Ok(msg.into_inner());
      }
    }
  }

  pub async fn next(&mut self) -> Result<Message, PnpError> {
    self.next_tagged(self.tag).await
  }
}
