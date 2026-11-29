
use crate::market::{
    book_update::{BookEvent, BookLevelUpdate, BookUpdate}, 
    processor::BookEventProcessor,
};
use std::time::{Duration, Instant};


use anyhow::{bail, Context, Result};
use futures_util::{SinkExt, StreamExt};
use rust_decimal::Decimal;
use serde::Deserialize;
use tokio_tungstenite::{
    connect_async,
    tungstenite::Message,
};
use tokio_util::sync::CancellationToken;


#[derive(Deserialize)]
#[serde(rename_all="lowercase")]
enum CoinbaseEventType {
    Snapshot,
    Update,
}

#[derive(Deserialize)]
struct CoinbaseL2Update {
    side: CoinbaseSide,
    price_level: Decimal,
    new_quantity: Decimal,
}

#[derive(Deserialize)]
#[serde(rename_all="lowercase")]
enum CoinbaseSide {
    Bid,
    Offer,
}

#[derive(Deserialize)]
struct CoinbaseL2Message {
    events: Vec<CoinbaseL2Event>
}

#[derive(Deserialize)]
struct CoinbaseL2Event {
    #[serde(rename = "type")]
    event_type: CoinbaseEventType,
    product_id: String,
    updates: Vec<CoinbaseL2Update>,
}

pub struct CoinbaseGateway<T: BookEventProcessor> {
    book_processor: T,
    coinbase_path: String,
    product_id: String,
    last_sequence_num: Option<u64>,
}

impl<T: BookEventProcessor> CoinbaseGateway<T> {
    pub fn new(
        book_processor: T,
        coinbase_path: String, 
        product_id: String,
    ) -> Self {
        Self {
            book_processor,
            coinbase_path,
            product_id,
            last_sequence_num: None,
        }
    }

    async fn run_connection(
        &mut self,
        shutdown: &CancellationToken,
    ) -> Result<()> {
        let (mut ws, _) = tokio::select! {
            _ = shutdown.cancelled() => {
                return Ok(());
            }

            result = connect_async(&self.coinbase_path) => {
                result?
            }
        };

        let subscription = serde_json::json!({
            "type": "subscribe",
            "product_ids": [&self.product_id],
            "channel": "level2",
        });

        ws.send(Message::Text(subscription.to_string().into()))
            .await?;

        let heartbeat = serde_json::json!({
            "type": "subscribe",
            "channel": "heartbeats",
        });

        ws.send(Message::Text(heartbeat.to_string().into()))
            .await?;

        loop {
            let message = tokio::select! {
                biased;

                _ = shutdown.cancelled() => {
                    self.book_processor.invalidate_book();

                    let _ = tokio::time::timeout(
                        Duration::from_secs(2),
                        ws.close(None),
                    ).await;

                    return Ok(());
                }

                result = tokio::time::timeout(
                    Duration::from_secs(5),
                    ws.next(),
                ) => {
                    result
                        .context("Coinbase WebSocket read timeout")?
                        .context("Coinbase WebSocket stream ended")?
                        .context("Coinbase WebSocket receive failed")?
                }
            };

            match message {
                Message::Text(payload) => {
                    self.handle_payload(
                        payload.as_str(),
                        Instant::now(),
                    )?;
                }

                Message::Close(frame) => {
                    bail!("Coinbase closed connection: {frame:?}");
                }

                _ => {}
            }
        }
    }


    pub async fn run(
        mut self,
        shutdown: CancellationToken,
    ) -> Result<()> {
        let mut backoff = Duration::from_millis(500);

        while !shutdown.is_cancelled() {
            self.last_sequence_num = None;
            self.book_processor.invalidate_book();

            let started_at = Instant::now();

            let result = self.run_connection(&shutdown).await;

            self.book_processor.invalidate_book();

            if shutdown.is_cancelled() {
                break;
            }

            if let Err(err) = result {
                tracing::warn!(
                    error = %err,
                    "Coinbase connection failed"
                );
            }

            if started_at.elapsed() >= Duration::from_secs(30) {
                backoff = Duration::from_millis(500);
            }

            tokio::select! {
                _ = shutdown.cancelled() => {
                    break;
                }

                _ = tokio::time::sleep(backoff) => {}
            }

            backoff = (backoff * 2)
                .min(Duration::from_secs(10));
        }

        tracing::info!("Coinbase gateway stopped");

        Ok(())
    }

    fn handle_payload(
        &mut self,
        payload: &str,
        received_at: Instant,
    ) -> Result<()> {
        let raw: serde_json::Value =
            serde_json::from_str(payload)
                .context("Invalid Coinbase JSON")?;

        if raw.get("type").and_then(|v| v.as_str()) == Some("error") {
            bail!("Coinbase error: {raw}");
        }

        let Some(sequence_num) = raw.get("sequence_num").and_then(|v| v.as_u64()) else {
            bail!("Sequesnce number missing");
        };

        if let Some(last_sequence_num) = self.last_sequence_num {
            if sequence_num <= last_sequence_num {
                return Ok(());
            };

            if sequence_num != (last_sequence_num + 1) {
                self.book_processor.invalidate_book();

                bail!("Sequence missed, need to reconcile")
            }
        }

        self.last_sequence_num = Some(sequence_num);

        if raw.get("channel").and_then(|v| v.as_str()) != Some("l2_data") {
            return Ok(());
        }

        let parsed_message = serde_json::from_value::<CoinbaseL2Message>(raw)
                .context("Invalid Coinbase L2 message")?;

        for event in parsed_message.events {
            if event.product_id != self.product_id {
                continue;
            }

            self.book_processor.process_book_event(
                event.into(),
                received_at,
            )?;
        }

        Ok(())
    }
}


impl From<CoinbaseL2Event> for BookEvent {
    fn from(event: CoinbaseL2Event) -> Self {
        let mut bids = Vec::new();
        let mut asks = Vec::new();

        for update in event.updates {
            let level = BookLevelUpdate {
                price: update.price_level,
                quantity: update.new_quantity,
            };

            match update.side {
                CoinbaseSide::Bid => {bids.push(level)}
                CoinbaseSide::Offer => {asks.push(level)}
            };
        }

        let book_update = BookUpdate{bids, asks};

        match event.event_type {
            CoinbaseEventType::Snapshot => {
                BookEvent::Snapshot(book_update)
            }
            CoinbaseEventType::Update => {
                BookEvent::Update(book_update)
            }
        }
    }
}
