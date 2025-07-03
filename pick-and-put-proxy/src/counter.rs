use std::sync::OnceLock;

static COUNT: OnceLock<futures_util::lock::Mutex<u8>> = OnceLock::new();

pub async fn neoden5_id() -> u8 {
  let mut lock = COUNT
    .get_or_init(|| futures_util::lock::Mutex::new(0))
    .lock()
    .await;

  *lock = lock.wrapping_add(1);
  *lock
}

static SEQ: std::sync::Mutex<u8> = std::sync::Mutex::new(0);
pub fn seq() -> u8 {
  let mut lock = SEQ.lock().expect("Could not lock SEQ");
  *lock = lock.wrapping_add(1);
  *lock
}
