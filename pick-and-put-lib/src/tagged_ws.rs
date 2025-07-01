use futures_util::{SinkExt, StreamExt};
use tokio::net::TcpStream;
use tokio_tungstenite::{MaybeTlsStream, WebSocketStream, connect_async};

use crate::{
  MaybeTag, PnpError,
  messages::AnyMessage,
  requests::Request,
  utils::{from_message, into_message},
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
    let request: Request = request.into();
    let tagged = MaybeTag::tagged(self.tag, request);
    let serialized = into_message(&tagged)?;

    self
      .ws
      .send(serialized)
      .await
      .map_err(|e| PnpError::Tungstenite(e.to_string()))?;

    Ok(())
  }

  pub async fn send_recv(&mut self, request: impl Into<Request>) -> Result<AnyMessage, PnpError> {
    let request: Request = request.into();
    let unique_tag = self.tag.wrapping_mul(self.counter);
    self.counter = self.counter.wrapping_add(1);

    let tagged = MaybeTag::tagged(unique_tag, request);
    let serialized = into_message(&tagged)?;

    self
      .ws
      .send(serialized)
      .await
      .map_err(|e| PnpError::Tungstenite(e.to_string()))?;

    self.next_tagged(unique_tag).await
  }

  pub async fn next_any(&mut self) -> Result<MaybeTag<AnyMessage>, PnpError> {
    let resp = self
      .ws
      .next()
      .await
      .ok_or(PnpError::Tungstenite("WebSocket closed".to_string()))?
      .map_err(|e| PnpError::Tungstenite(e.to_string()))?;

    let msg: MaybeTag<AnyMessage> = from_message(resp)?;

    if msg.inner().is_error() {
      let AnyMessage::Error(e) = msg.into_inner() else {
        unreachable!("we are sure this is an error message");
      };

      return Err(e);
    }

    Ok(msg)
  }

  pub async fn next_tagged(&mut self, tag: u32) -> Result<AnyMessage, PnpError> {
    loop {
      let msg = self.next_any().await?;

      if msg.is_tagged_with(tag) {
        return Ok(msg.into_inner());
      }
    }
  }

  pub async fn next(&mut self) -> Result<AnyMessage, PnpError> {
    self.next_tagged(self.tag).await
  }
}
