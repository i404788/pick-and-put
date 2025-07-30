use std::{
  collections::BTreeMap,
  sync::{Arc, OnceLock},
  time::Duration,
};

use tokio::{
  net::{ToSocketAddrs, UdpSocket},
  time::timeout,
};

use crate::PnpError;

pub static UDP_SOCKETS: OnceLock<BTreeMap<u16, Arc<SimpleUdp>>> = OnceLock::new();

pub fn get_udp_socket<'a>(port: u16) -> &'a Arc<SimpleUdp> {
  UDP_SOCKETS
    .get()
    .and_then(|sockets| sockets.get(&port))
    .unwrap()
}

pub struct SimpleUdp(pub UdpSocket);

impl SimpleUdp {
  const UDP_TIMEOUT: Duration = Duration::from_millis(50);

  pub async fn new(port: u16) -> Self {
    let socket = std::net::UdpSocket::bind(format!("0.0.0.0:{port}")).unwrap();
    let socket = socket2::Socket::from(socket);
    socket.set_recv_buffer_size(1024 * 1024).unwrap();
    socket.set_nonblocking(true).unwrap();

    Self(tokio::net::UdpSocket::from_std(socket.into()).unwrap())
  }

  pub fn drain(&self) {
    let mut buf = [0u8; 128];
    while let Ok((size, addr)) = self.0.try_recv_from(&mut buf) {
      log::debug!("Drained {size} bytes from {addr}")
    }
  }

  pub async fn recv_buff(&self, buf: &mut [u8]) -> crate::Result<usize> {
    match timeout(Self::UDP_TIMEOUT, self.recv_buff_no_timeout(buf)).await {
      Ok(resp) => resp,
      Err(_) => Err(PnpError::Recv(format!(
        "Timedout after {}ms",
        Self::UDP_TIMEOUT.as_millis()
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
