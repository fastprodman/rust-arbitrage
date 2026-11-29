mod gateway;
mod market;
mod strategy;
mod api;
mod shutdown;

use tokio::task::JoinSet;
use tokio_util::sync::CancellationToken;
use crate::api::server;
use crate::api::state::ApiState;
use crate::gateway::coinbase::CoinbaseGateway;
use crate::market::book_processor::BookProcessor;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let (coinbase_quote_processor, coinbase_state) =  BookProcessor::new(
        "BTC-USD".to_string(),
        20,
    );

    let coinbase_gateway = CoinbaseGateway::new(
       coinbase_quote_processor,
        "wss://advanced-trade-ws.coinbase.com".to_string(),
        "BTC-USD".to_string(),
    );

    let cancellation = CancellationToken::new();

    let api_state = ApiState{
        coinbase: coinbase_state,
    };

    let mut exit_result = Ok(());

    let mut tasks = JoinSet::<anyhow::Result<()>>::new();

    tasks.spawn(
        coinbase_gateway.run(cancellation.clone())
    );

    tasks.spawn(
        server::run(api_state, cancellation.clone())
    );

    tokio::select! {
        _ = shutdown::shutdown_signal() => {}

        result = tasks.join_next() => {
            exit_result = match result {
                Some(Ok(Err(err))) => Err(err),
                Some(Err(err)) => Err(err.into()),
                _ => Err(anyhow::anyhow!(
                    "Application task exited unexpectedly"
                )),
            };
        }
    }

    cancellation.cancel();

    while let Some(result) = tasks.join_next().await {
        match result {
            Ok(Ok(())) => {}

            Ok(Err(err)) => {
                tracing::error!(error = %err, "Task failed");
            }

            Err(err) => {
                tracing::error!(error = %err, "Join failed");
            }
        }
    }

    tracing::info!("Application stopped");

    exit_result
}
