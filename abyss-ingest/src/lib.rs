use abyss_core::{Trade, Quote};
use abyss_infra::AbyssInfra;
use anyhow::Result;
use rand::Rng;
use std::time::Duration;
use tokio::time;

pub struct MarketSimulator {
    infra: AbyssInfra,
}

impl MarketSimulator {
    pub fn new(infra: AbyssInfra) -> Self {
        Self { infra }
    }

    pub async fn run(&self) -> Result<()> {
        let symbols = vec!["AAPL", "GOOGL", "MSFT", "AMZN", "TSLA"];
        let mut interval = time::interval(Duration::from_millis(100));

        loop {
            interval.tick().await;
            
            let (trade, quote) = {
                let mut rng = rand::thread_rng();
                let symbol = symbols[rng.gen_range(0..symbols.len())];
                let price = rng.gen_range(100.0..200.0);

                // Create Trade
                let trade = Trade {
                    symbol: symbol.to_string(),
                    price,
                    size: rng.gen_range(1.0..1000.0),
                    exchange: "NASDAQ".to_string(),
                    timestamp: chrono::Utc::now().timestamp_micros(),
                    conditions: vec!["@".to_string()],
                };

                // Create Quote
                let quote = Quote {
                    symbol: symbol.to_string(),
                    bid_price: price - 0.05,
                    bid_size: rng.gen_range(100.0..500.0),
                    ask_price: price + 0.05,
                    ask_size: rng.gen_range(100.0..500.0),
                    timestamp: chrono::Utc::now().timestamp_micros(),
                    exchange: "NASDAQ".to_string(),
                };
                (trade, quote)
            };

            let payload = serde_json::to_vec(&trade)?;
            self.infra.nats.publish(format!("market.data.trade.{}", trade.symbol), payload.into()).await?;

            let payload = serde_json::to_vec(&quote)?;
            self.infra.nats.publish(format!("market.data.quote.{}", quote.symbol), payload.into()).await?;
        }
    }
}
