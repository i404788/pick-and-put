use std::{
  mem,
  ops::{Deref, DerefMut},
};

use tokio::sync::{
  RwLock, RwLockReadGuard, RwLockWriteGuard,
  watch::{Receiver, Sender, channel},
};

/// A subscribable value that can be read and written to, and notifies subscribers on change.
/// Uses a RwLock for the value and a broadcast channel for notifications.
/// The channel has a buffer size of 3, so if more than 3 updates are
pub struct WatchValue<T: Clone> {
  lock: RwLock<T>,
  channel: (Sender<T>, Receiver<T>),
}

impl<T: Clone> WatchValue<T> {
  pub fn new(value: T) -> Self {
    Self {
      lock: RwLock::new(value.clone()),
      channel: channel(value),
    }
  }

  /// Reads and then immediately clones the value.
  /// Same as `.read().await.clone()`
  #[inline(always)]
  #[deprecated(note = "use .cloned() instead")]
  pub async fn read_clone(&self) -> T {
    self.lock.read().await.clone()
  }

  /// Locks the value for reading, and returns a guard.
  pub async fn read(&self) -> RwLockReadGuard<'_, T> {
    self.lock.read().await
  }

  /// Locks the value for writing, and returns a guard that will broadcast the new value on drop.
  pub async fn write(&self) -> ChannelValueLock<'_, T> {
    ChannelValueLock(self, self.lock.write().await)
  }

  /// Clones the current value.
  pub async fn cloned(&self) -> T {
    self.lock.read().await.clone()
  }

  /// Replaces the value and returns the old value.
  pub async fn replace(&self, value: T) -> T {
    let old_value = mem::replace(self.lock.write().await.deref_mut(), value.clone());
    self.broadcast(value);
    old_value
  }

  pub fn subscribe(&self) -> Receiver<T> {
    self.channel.0.subscribe()
  }

  pub fn stream(&self) -> impl futures::Stream<Item = T> {
    let mut sub = self.subscribe();
    sub.mark_changed();

    futures::stream::unfold(sub, |mut rx| async move {
      rx.changed().await.ok()?;
      let value = rx.borrow_and_update().clone();
      Some((value, rx))
    })
  }

  fn broadcast(&self, value: T) {
    let sender = &self.channel.0;
    if let Err(e) = sender.send(value) {
      log::error!("Failed to send channel value update: {e}");
    }
  }
}

pub struct ChannelValueLock<'a, T: Clone>(pub &'a WatchValue<T>, pub RwLockWriteGuard<'a, T>);

impl<T: Clone> Deref for ChannelValueLock<'_, T> {
  type Target = T;

  fn deref(&self) -> &Self::Target {
    self.1.deref()
  }
}

impl<T: Clone> DerefMut for ChannelValueLock<'_, T> {
  fn deref_mut(&mut self) -> &mut Self::Target {
    self.1.deref_mut()
  }
}

impl<T: Clone> Drop for ChannelValueLock<'_, T> {
  fn drop(&mut self) {
    self.0.broadcast(self.1.clone());
  }
}
