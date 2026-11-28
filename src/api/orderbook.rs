use serde::{Deserialize, Serialize};
use std::sync::Arc;
use axum::{
    extract::{Path, State},
    http::StatusCode,
    Json,
};

use crate::{
    api::state::ApiState, 
    market::state::MarketState,
};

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

#[derive(Deserialize)]
pub struct OrderBookQuery {
    pub depth: Option<usize>,
}

pub async fn get_coinbase_orderbook(
    State(state): State<ApiState>,
    Path(exchange): Path<String>,
) -> Result<Json<OrderBookResponse>, StatusCode> {
    let snapshot: Option<Arc<MarketState>> = match exchange.as_str() {
        "coinbase" => state.coinbase.borrow().to_owned(),
        _ => None,
    };

    let Some(snapshot) = snapshot else {
        return Err(StatusCode::SERVICE_UNAVAILABLE);
    };

    let order_book_response = OrderBookResponse{
        exchange: exchange,
        symbol: snapshot.symbol.clone(),
        age_ms: snapshot.received_at.elapsed().as_millis(),
        bids: snapshot.bids.iter().map(|price_level|{
            PriceLevelResponse{
                price: price_level.price.to_string(),
                quantity: price_level.quantity.to_string(),
            }
        }).collect(),
        asks: snapshot.asks.iter().map(|price_level|{
            PriceLevelResponse{
                price: price_level.price.to_string(),
                quantity: price_level.quantity.to_string(),
            }
        }).collect(),
    };

    Ok(Json(order_book_response))
}

 