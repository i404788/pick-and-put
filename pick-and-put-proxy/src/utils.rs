use std::{sync::LazyLock, time::Duration};

use tokio::{
  net::{ToSocketAddrs, UdpSocket},
  sync::Mutex,
  time::timeout,
};

use crate::{PnpError, seq};

const UDP_TIMEOUT: Duration = Duration::from_millis(50);

pub struct SimpleUdp(UdpSocket);

impl SimpleUdp {
  pub async fn new(port: u16) -> Self {
    let socket = std::net::UdpSocket::bind(format!("0.0.0.0:{port}")).unwrap();
    let socket = socket2::Socket::from(socket);
    socket.set_recv_buffer_size(1024 * 1024).unwrap();
    socket.set_nonblocking(true).unwrap();

    Self(tokio::net::UdpSocket::from_std(socket.into()).unwrap())
  }

  pub fn drain(&self) {
    let mut buf = [0u8; 128];
    while let Ok(size) = self.0.try_recv(&mut buf) {
      log::debug!("Drained {size} bytes")
    }
  }

  pub async fn recv_buff(&self, buf: &mut [u8]) -> crate::Result<usize> {
    match timeout(UDP_TIMEOUT, self.recv_buff_no_timeout(buf)).await {
      Ok(resp) => resp,
      Err(_) => Err(PnpError::Recv(format!(
        "Timedout after {}ms",
        UDP_TIMEOUT.as_millis()
      ))),
    }
  }

  pub async fn recv_buff_no_timeout(&self, buf: &mut [u8]) -> crate::Result<usize> {
    self
      .0
      .recv(buf)
      .await
      .map_err(|e| PnpError::Recv(e.to_string()))
  }

  pub async fn recv(&self) -> crate::Result<Vec<u8>> {
    let mut buf = vec![0u8; 1024];
    let size = self.recv_buff(&mut buf).await?;
    buf.truncate(size);
    Ok(buf)
  }

  pub async fn send_to<A: ToSocketAddrs>(&self, addr: A, buf: &[u8]) -> crate::Result<usize> {
    self
      .0
      .send_to(buf, addr)
      .await
      .map_err(|e| PnpError::Send(e.to_string()))
  }

  pub async fn send_recv<A: ToSocketAddrs>(&self, addr: A, buf: &[u8]) -> crate::Result<Vec<u8>> {
    self.send_to(addr, buf).await?;
    self.recv().await
  }
}

pub struct PacketBuilder<const S: usize>(usize, [u8; S]);
impl<const S: usize> PacketBuilder<S> {
  pub const fn new() -> Self {
    Self(0, [0; S])
  }

  pub fn push_seq(&mut self) -> &mut Self {
    self.push(seq());
    self
  }

  pub fn push(&mut self, byte: u8) -> &mut Self {
    debug_assert!(self.0 <= S, "PacketBuilder did not fill the buffer");

    self.1[self.0] = byte;
    self.0 += 1;
    self
  }

  pub fn extend(&mut self, bytes: &[u8]) -> &mut Self {
    debug_assert!(
      self.0 + bytes.len() <= S,
      "PacketBuilder did not fill the buffer. ({} <= {S})",
      self.0 + bytes.len()
    );

    for &byte in bytes {
      self.push(byte);
    }

    self
  }

  pub fn build(self) -> [u8; S] {
    debug_assert!(
      self.0 == S,
      "PacketBuilder did not fill the buffer {} != {S}",
      self.0
    );
    self.1
  }
}

impl<const S: usize> Default for PacketBuilder<S> {
  fn default() -> Self {
    Self::new()
  }
}

pub struct Subscribable<T: Clone> {
  subs: LazyLock<Mutex<Vec<tokio::sync::mpsc::Sender<T>>>>,
}

impl<T: Clone> Subscribable<T> {
  pub const fn new() -> Self {
    Self {
      subs: LazyLock::new(Default::default),
    }
  }

  pub async fn subscribe(&self) -> impl futures::Stream<Item = T> {
    let (tx, rx) = tokio::sync::mpsc::channel(100);
    self.subs.lock().await.push(tx);
    futures::stream::unfold(rx, |mut rx| async move { Some((rx.recv().await?, rx)) })
  }

  pub async fn send(&self, item: T) {
    let subs = self.subs.lock().await;
    for sub in subs.iter() {
      let _ = sub.try_send(item.clone());
    }
  }
}

#[macro_export]
macro_rules! ensure {
  (ARG, $cond: expr, $($arg:tt)*) => {
    #[allow(clippy::neg_cmp_op_on_partial_ord)]
    if !($cond) {
      return Err($crate::PnpError::BadRequest(format!($($arg)*)));
    }
  };
  ($cond: expr, $($arg:tt)*) => {
    if !($cond) {
      return Err($crate::PnpError::UnexpectedError(format!($($arg)*)));
    }
  };
}

#[macro_export]
macro_rules! time {
  ($name: literal, $cond: block) => {{
    let start = std::time::Instant::now();
    let result = $cond;
    let duration = start.elapsed();
    debug!("{} took: {}ms", $name, duration.as_millis());
    result
  }};
}
