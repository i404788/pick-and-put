use std::sync::LazyLock;

use tokio::sync::{Mutex, mpsc::Sender};

#[deprecated = "use `RwValueChannel` instead"]
pub struct Notifier<T: Clone> {
  subs: LazyLock<Mutex<Vec<Sender<T>>>>,
}

impl<T: Clone> Notifier<T> {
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

  pub async fn send(&self, item: &T) {
    let mut subs = self.subs.lock().await;
    for (i, sub) in subs.iter().enumerate() {
      if sub.is_closed() {
        continue;
      }

      if let Err(e) = sub.try_send(item.clone()) {
        log::warn!("Failed to send item to subscriber {i}: {e}");
      }
    }

    subs.retain(|f| !f.is_closed() && f.capacity() > 0);
  }
}

impl<T: Clone + std::marker::Send + std::marker::Sync> Notifier<T> {
  pub fn send_and_forget(&'static self, item: T) {
    tokio::spawn(async move { self.send(&item).await });
  }
}

impl<T: Clone> Default for Notifier<T> {
  fn default() -> Self {
    Self::new()
  }
}
