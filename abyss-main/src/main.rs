use abyss_infra::AbyssInfra;
use abyss_ingest::MarketSimulator;
use abyss_store::TradeStore;
use abyss_tui::{TuiEngine, panels::{
    WeisPanel, GraphPanel, QuotePanel, TapePanel, NewsPanel,
    OrderManagementPanel, QuoteRecapPanel, FxGoPanel, EcoPanel, BxtPanel, ChatPanel, HelpPanel,
    AppState, MarketTicker
}};
use abyss_core::Trade;
use anyhow::Result;
use crossterm::event::{self, Event, KeyCode};
use std::time::Duration;
use futures::StreamExt;
use clap::Parser;
use std::sync::{Arc, Mutex};
use std::collections::HashMap;
use tokio_tungstenite::{connect_async, tungstenite::protocol::Message};
use url::Url;
use serde::Deserialize;

#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
struct Args {
    /// Run in offline demo mode (no Docker required)
    #[arg(long)]
    demo: bool,
}

#[derive(Deserialize, Debug)]
struct BinanceTrade {
    s: String, // Symbol
    p: String, // Price
    q: String, // Quantity
}

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt::init();
    let args = Args::parse();

    // Shared State for TUI
    let app_state = AppState {
        market_data: Arc::new(Mutex::new(HashMap::new())),
    };

    // Initialize TUI
    let mut tui = TuiEngine::new()?;

    // Add Panels with State
    tui.wm.add_panel(Box::new(WeisPanel { state: app_state.clone() }));
    tui.wm.add_panel(Box::new(GraphPanel::new()));
    tui.wm.add_panel(Box::new(QuotePanel { state: app_state.clone() }));
    tui.wm.add_panel(Box::new(TapePanel));
    tui.wm.add_panel(Box::new(NewsPanel));
    tui.wm.add_panel(Box::new(OrderManagementPanel));
    tui.wm.add_panel(Box::new(QuoteRecapPanel));
    tui.wm.add_panel(Box::new(FxGoPanel));
    tui.wm.add_panel(Box::new(EcoPanel));
    tui.wm.add_panel(Box::new(BxtPanel));
    tui.wm.add_panel(Box::new(ChatPanel));
    tui.wm.add_panel(Box::new(HelpPanel));

    if args.demo {
        // --- DEMO MODE with LIVE BINANCE DATA ---
        let state_clone = app_state.clone();
        tokio::spawn(async move {
            let url = Url::parse("wss://stream.binance.com:9443/ws/btcusdt@trade/ethusdt@trade/solusdt@trade/bnbusdt@trade/xrpusdt@trade").unwrap();
            match connect_async(url).await {
                Ok((ws_stream, _)) => {
                    let (_, mut read) = ws_stream.split();
                    while let Some(msg) = read.next().await {
                        if let Ok(Message::Text(text)) = msg {
                            if let Ok(trade) = serde_json::from_str::<BinanceTrade>(&text) {
                                let price = trade.p.parse::<f64>().unwrap_or(0.0);
                                let volume = trade.q.parse::<f64>().unwrap_or(0.0);
                                let symbol = trade.s.to_uppercase();
                                
                                let mut data = state_clone.market_data.lock().unwrap();
                                let prev_price = data.get(&symbol).map(|t| t.price).unwrap_or(price);
                                let change_pct = ((price - prev_price) / prev_price) * 100.0;
                                
                                data.insert(symbol, MarketTicker {
                                    symbol: trade.s,
                                    price,
                                    change_pct,
                                    volume,
                                });
                            }
                        }
                    }
                }
                Err(e) => eprintln!("Failed to connect to Binance: {}", e),
            }
        });
    } else {
        // --- PRODUCTION MODE (NATS + ClickHouse) ---
        let infra = AbyssInfra::new("nats://localhost:4222", "http://localhost:8123").await?;
        infra.setup_streams().await?;

        let store = TradeStore::new(infra.clone()); 
        let simulator = MarketSimulator::new(infra.clone());
        
        tokio::spawn(async move {
            if let Err(e) = simulator.run().await {
                eprintln!("Market Simulator Error: {}", e);
            }
        });

        let mut trade_sub = infra.client.subscribe("market.data.trade.>").await?;
        let store_clone = store.clone(); 
        tokio::spawn(async move {
            while let Some(msg) = trade_sub.next().await {
                if let Ok(trade) = serde_json::from_slice::<Trade>(&msg.payload) {
                    if let Err(e) = store_clone.insert_trade(trade).await {
                        eprintln!("Store Error: {}", e);
                    }
                }
            }
        });
    }

    // Main Event Loop
    loop {
        tui.draw()?;

        if event::poll(Duration::from_millis(16))? {
            if let Event::Key(key) = event::read()? {
                if let KeyCode::Char('q') = key.code {
                    break;
                }
            }
        }
    }

    tui.cleanup()?;
    Ok(())
}
