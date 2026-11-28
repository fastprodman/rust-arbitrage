use std::sync::Arc;
use tokio::sync::watch;

use crate::market::state::MarketState;

pub struct ApiState {
    pub coinbase: watch::Receiver<Option<Arc<MarketState>>>
}