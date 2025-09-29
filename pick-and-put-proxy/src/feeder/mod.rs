use protocol::neoden_k1830::feeder::FeederMan;
use tokio::sync::OnceCell;

#[qubit::ts]
#[derive(Debug, Clone, Copy, serde::Deserialize, serde::Serialize)]
pub enum FeederAction {
  Open,
  Close,
}

static FEEDERMAN: tokio::sync::OnceCell<tokio::sync::Mutex<FeederMan>> = OnceCell::const_new();

pub async fn get_feederman() -> &'static tokio::sync::Mutex<FeederMan> {
  FEEDERMAN
    .get_or_init(async || tokio::sync::Mutex::new(FeederMan::new().await))
    .await
}
