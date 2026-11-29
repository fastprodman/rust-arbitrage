use axum::{routing::get, Router};
use tokio::net::TcpListener;
use tokio_util::sync::CancellationToken;

use crate::api::{orderbook::get_orderbook, state::ApiState};

pub async fn run(
    state: ApiState,
    shutdown: CancellationToken,
) -> anyhow::Result<()> {
    let app = Router::new().route(
            "/api/{exchange}", 
            get(get_orderbook),
        ).with_state(state);

    let bind_address = std::env::var("API_BIND_ADDR")
        .unwrap_or_else(|_| "127.0.0.1:8080".to_owned());
    let listener = TcpListener::bind(&bind_address).await?;

    axum::serve(listener, app)
    .with_graceful_shutdown(shutdown.cancelled_owned())
    .await?;

    Ok(())
}
