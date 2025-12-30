use serde::{Deserialize, Serialize};
use chrono::{DateTime, Utc};
use uuid::Uuid;
use clickhouse::Row;

#[derive(Debug, Clone, Serialize, Deserialize, Row)]
pub struct Trade {
    pub symbol: String,
    pub price: f64,
    pub size: f64,
    pub exchange: String,
    pub timestamp: i64, // Unix timestamp in microseconds
    pub conditions: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Quote {
    pub symbol: String,
    pub bid_price: f64,
    pub bid_size: f64,
    pub ask_price: f64,
    pub ask_size: f64,
    pub timestamp: i64,
    pub exchange: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NewsItem {
    pub id: String,
    pub headline: String,
    pub source: String,
    pub url: Option<String>,
    pub timestamp: i64,
    pub summary: Option<String>,
    pub sentiment: f32, // -1.0 to 1.0
    pub symbols: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum MarketEvent {
    Trade(Trade),
    Quote(Quote),
    News(NewsItem),
    SystemMessage(String),
}
