use std::sync::OnceLock;

use futures_util::lock::Mutex;

static COUNT: OnceLock<Mutex<u8>> = OnceLock::new();

pub async fn neoden5_id() -> u8 {
  let mut lock = COUNT.get_or_init(|| Mutex::new(0)).lock().await;
  *lock = lock.wrapping_add(1);
  *lock
}
