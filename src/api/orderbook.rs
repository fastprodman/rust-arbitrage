use serde::{Deserialize, Serialize};
use std::sync::Arc;
use axum::{
    Json, extract::{Path, Query, State}, http::StatusCode,
};

use crate::{
    api::state::ApiState, 
    market::state::{MarketState, PriceLevel},
};

#[derive(Deserialize)]
pub struct OrderBookQuery {
    pub depth: Option<usize>
}

#[derive(Serialize)]
pub struct OrderBookResponse {
    pub exchange: String,
    pub symbol: String,
    pub age_ms: u128,
    pub bids: Vec<PriceLevelResponse>,
    pub asks: Vec<PriceLevelResponse>,
}

#[derive(Serialize)]
pub struct PriceLevelResponse {
    pub price: String,
    pub quantity: String,
}

impl From<&PriceLevel> for PriceLevelResponse {
    fn from(value: &PriceLevel) -> Self {
        Self{
            price: value.price.to_string(),
            quantity: value.quantity.to_string(),
        }
    }
}

pub async fn get_coinbase_orderbook(
    State(state): State<ApiState>,
    Path(exchange): Path<String>,
    Query(query):  Query<OrderBookQuery>,
) -> Result<Json<OrderBookResponse>, StatusCode> {
    let snapshot: Option<Arc<MarketState>> = match exchange.as_str() {
        "coinbase" => state.coinbase.borrow().as_ref().cloned(),
        _ => None,
    };

    let Some(snapshot) = snapshot else {
        return Err(StatusCode::SERVICE_UNAVAILABLE);
    };

    let depth = query.depth.unwrap_or(20).clamp(1, 20);

    let order_book_response = OrderBookResponse{
        exchange: exchange,
        symbol: snapshot.symbol.clone(),
        age_ms: snapshot.received_at.elapsed().as_millis(),
        bids: snapshot.bids.iter().take(depth).map(PriceLevelResponse::from).collect(),
        asks: snapshot.asks.iter().map(PriceLevelResponse::from).collect(),
    };

    Ok(Json(order_book_response))
}

 