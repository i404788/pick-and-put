use std::sync::RwLock;

static HEAD_MEMORY: RwLock<(f32, f32)> = RwLock::new((0.0, 0.0));

#[inline(always)]
pub(super) fn set_memory(x: f32, y: f32) {
  let mut mem = HEAD_MEMORY.write().unwrap();
  *mem = (x, y);
}

#[inline(always)]
pub(super) fn get_memory() -> (f32, f32) {
  *HEAD_MEMORY.read().unwrap()
}

#[inline(always)]
pub(super) fn is_there(x: f32, y: f32) -> bool {
  get_memory() == (x, y)
}
