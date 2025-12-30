use abyss_core::Trade;
use abyss_infra::AbyssInfra;
use anyhow::Result;
use clickhouse::Client;

#[derive(Clone)]
pub struct TradeStore {
    client: Client,
}

impl TradeStore {
    pub fn new(infra: AbyssInfra) -> Self {
        Self {
            client: infra.clickhouse,
        }
    }

    pub async fn init_schema(&self) -> Result<()> {
        self.client
            .query(
                "CREATE TABLE IF NOT EXISTS trades (
                    symbol String,
                    price Float64,
                    size Float64,
                    exchange String,
                    timestamp Int64,
                    conditions Array(String)
                ) ENGINE = MergeTree()
                ORDER BY (symbol, timestamp)",
            )
            .execute()
            .await?;
        Ok(())
    }

    pub async fn insert_trade(&self, trade: Trade) -> Result<()> {
        let mut insert = self.client.insert("trades")?;
        insert.write(&trade).await?;
        insert.end().await?;
        Ok(())
    }
}
