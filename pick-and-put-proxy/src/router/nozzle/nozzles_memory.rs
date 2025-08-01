/// A quick and dirty way to prevent any more Nozzle heads from braking.
///
///
use crate::router::nozzle::NOZZLE_COUNT;

use std::sync::LazyLock;
use tokio::sync::{RwLock, RwLockMappedWriteGuard, RwLockReadGuard, RwLockWriteGuard};

pub enum NozzleMemoryState {
  Idle,
  SuckingUnknown, // Sucking but unsure if there may be a component on the nozzle.
  SuckingEmpty,   // Sucking but sure no component is on the nozzle.
  Component {
    offset_x: f32,
    offset_y: f32,
    angle: f32,
  },
}

pub struct NozzleMemory {
  pub state: NozzleMemoryState,
  pub position: i16,
}

impl NozzleMemory {
  pub const fn idle() -> Self {
    Self {
      state: NozzleMemoryState::Idle,
      position: 2600,
    }
  }

  pub async fn get<'a>(nozzle_id: u8) -> RwLockReadGuard<'a, Self> {
    let mem = NOZZLE_MEMORY.read().await;
    RwLockReadGuard::map(mem, |m| m.get(nozzle_id as usize - 1).unwrap())
  }

  pub async fn get_mut<'a>(nozzle_id: u8) -> RwLockMappedWriteGuard<'a, Self> {
    let mem = NOZZLE_MEMORY.write().await;
    RwLockWriteGuard::map(mem, |f: &mut MEMORY| {
      f.get_mut(nozzle_id as usize - 1).unwrap()
    })
  }

  pub async fn get_nozzles_down() -> Vec<u8> {
    let mem = NOZZLE_MEMORY.read().await;
    let mut out = Vec::new();

    for (id, nozzle) in mem.iter().enumerate() {
      if nozzle.position < 1900 {
        out.push(id as u8)
      }
    }

    out
  }
}

type MEMORY = [NozzleMemory; NOZZLE_COUNT as usize];

static NOZZLE_MEMORY: LazyLock<RwLock<MEMORY>> =
  LazyLock::new(|| RwLock::new([const { NozzleMemory::idle() }; NOZZLE_COUNT as usize]));
