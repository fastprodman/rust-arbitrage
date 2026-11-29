use axum::{routing::get, Router};
use tokio::net::TcpListener;

use crate::api::{orderbook::get_orderbook, state::ApiState};

pub async fn run(state: ApiState) -> anyhow::Result<()> {
    let app = Router::new().route(
            "/api/{exchange}", 
            get(get_orderbook),
        ).with_state(state);

    let listener = TcpListener::bind(
        "127.0.0.1:8080",
    ).await?;

    axum::serve(listener, app).await?;

    Ok(())
}