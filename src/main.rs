mod gateway;
mod market;
mod strategy;
mod api;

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

    _ = tokio::spawn(coinbase_gateway.run());

   let api_state = ApiState{
    coinbase: coinbase_state,
   };

   server::run(api_state).await?;

   Ok(())
}
