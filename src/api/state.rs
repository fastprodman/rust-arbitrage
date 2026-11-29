use std::sync::Arc;
use tokio::sync::watch;

use crate::market::state::MarketState;

#[derive(Clone)]
pub struct ApiState {
    pub coinbase: watch::Receiver<Option<Arc<MarketState>>>
}