/// A quick and dirty way to prevent any more Nozzle heads from braking.
///
///
use std::sync::RwLock;

use crate::router::nozzle::NOZZLE_COUNT;

static NOZZLE_MEMORY: RwLock<[bool; NOZZLE_COUNT as usize]> =
  RwLock::new([false; NOZZLE_COUNT as usize]);

pub(super) fn set_memory(nozzle_id: u8, down: bool) {
  let mut mem = NOZZLE_MEMORY.write().unwrap();
  mem[(nozzle_id - 1) as usize] = down;
}

pub fn get_nozzle_ids_down() -> Vec<u8> {
  let mem = NOZZLE_MEMORY.read().unwrap();
  mem[..]
    .iter()
    .enumerate()
    .filter_map(|(index, down)| if *down { Some(index as u8 + 1) } else { None })
    .collect()
}
