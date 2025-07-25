use std::sync::LazyLock;

use futures::lock::Mutex;
use tokio::sync::mpsc::Sender;

pub struct Subscribable<T: Clone> {
  subs: LazyLock<Mutex<Vec<Sender<T>>>>,
}

impl<T: Clone> Subscribable<T> {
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

  pub async fn send(&self, item: T) {
    let subs = self.subs.lock().await;
    for sub in subs.iter() {
      let _ = sub.try_send(item.clone());
    }
  }
}
