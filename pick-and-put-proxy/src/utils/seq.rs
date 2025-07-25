use std::sync::OnceLock;

use tokio::sync::Mutex;

static SEQ: std::sync::Mutex<u8> = std::sync::Mutex::new(0);
pub fn seq() -> u8 {
  let mut lock = SEQ.lock().expect("Could not lock SEQ");
  *lock = lock.wrapping_add(1);
  *lock
}
