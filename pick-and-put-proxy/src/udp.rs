use std::{
  collections::BTreeMap,
  sync::{Arc, OnceLock},
};

use crate::SimpleUdp;

pub static UDP_SOCKETS: OnceLock<BTreeMap<u16, Arc<SimpleUdp>>> = OnceLock::new();

pub fn get_udp_socket<'a>(port: u16) -> &'a Arc<SimpleUdp> {
  UDP_SOCKETS
    .get()
    .and_then(|sockets| sockets.get(&port))
    .unwrap()
}
