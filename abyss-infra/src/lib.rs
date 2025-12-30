use anyhow::Result;
use async_nats::jetstream::{self, Context};
use clickhouse::Client as ClickHouseClient;

#[derive(Clone)]
pub struct AbyssInfra {
    pub client: async_nats::Client,
    pub nats: Context,
    pub clickhouse: ClickHouseClient,
}

impl AbyssInfra {
    pub async fn new(nats_url: &str, clickhouse_url: &str) -> Result<Self> {
        // Connect to NATS
        let client = async_nats::connect(nats_url).await?;
        let nats_context = jetstream::new(client.clone());

        // Connect to ClickHouse
        let clickhouse_client = ClickHouseClient::default()
            .with_url(clickhouse_url)
            .with_user("default")
            .with_database("default");

        Ok(Self {
            client,
            nats: nats_context,
            clickhouse: clickhouse_client,
        })
    }

    pub async fn setup_streams(&self) -> Result<()> {
        let market_data_cfg = async_nats::jetstream::stream::Config {
            name: "MARKET_DATA".to_string(),
            subjects: vec!["market.data.>".to_string()],
            max_age: std::time::Duration::from_secs(86400), // 24h retention
            storage: async_nats::jetstream::stream::StorageType::File,
            ..Default::default()
        };

        self.nats.get_or_create_stream(market_data_cfg).await?;
        Ok(())
    }
}
