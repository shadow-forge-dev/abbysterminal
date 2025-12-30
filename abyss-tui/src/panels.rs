use crate::{Panel, Theme};
use ratatui::{
    layout::{Constraint, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Cell, Row, Table, Chart, Dataset, Axis, GraphType, Paragraph},
    Frame,
    symbols,
};
use crossterm::event::Event;
use anyhow::Result;
use std::sync::{Arc, Mutex};
use std::collections::HashMap;

// --- Shared Application State ---
#[derive(Debug, Clone, Default)]
pub struct AppState {
    pub market_data: Arc<Mutex<HashMap<String, MarketTicker>>>,
}

#[derive(Debug, Clone)]
pub struct MarketTicker {
    pub symbol: String,
    pub price: f64,
    pub change_pct: f64,
    pub volume: f64,
}

// --- Helper for Panel Chrome ---
fn draw_panel_chrome(f: &mut Frame, area: Rect, title: &str, id: &str, is_active: bool) -> Rect {
    let border_color = if is_active { Theme::BORDER_ACTIVE } else { Theme::BORDER_INACTIVE };
    
    let block = Block::default()
        .borders(Borders::ALL)
        .border_style(Style::default().fg(border_color));
    
    f.render_widget(block.clone(), area);
    
    let max_width = area.width.saturating_sub(2);
    let desired_width = (title.len() + id.len() + 7) as u16;
    let width = std::cmp::min(desired_width, max_width);
    
    let header_text = format!(" {}<GO> {} ", id, title);
    let header_style = if is_active { Theme::header_style() } else { Style::default().fg(Theme::TEXT_DIM) };
    
    let header = Paragraph::new(header_text)
        .style(header_style)
        .block(Block::default());
        
    let header_area = Rect {
        x: area.x + 1,
        y: area.y,
        width,
        height: 1,
    };
    f.render_widget(header, header_area);

    block.inner(area)
}

// --- WEIS Panel (Live Heatmap) ---
pub struct WeisPanel {
    pub state: AppState,
}
impl Panel for WeisPanel {
    fn title(&self) -> String { "WEIS".to_string() }
    fn id(&self) -> String { "1".to_string() }
    
    fn draw(&mut self, f: &mut Frame, area: Rect, is_active: bool) {
        let inner_area = draw_panel_chrome(f, area, &self.title(), &self.id(), is_active);
        
        let data = self.state.market_data.lock().unwrap();
        let symbols = vec!["BTCUSDT", "ETHUSDT", "SOLUSDT", "BNBUSDT", "XRPUSDT"];
        
        let mut rows = Vec::new();
        for sym in symbols {
            if let Some(ticker) = data.get(sym) {
                rows.push(Row::new(vec![
                    Cell::from(sym).style(Style::default().fg(Theme::AMBER)),
                    Cell::from(format!("{:.2}", ticker.price)).style(Style::default().fg(Theme::TEXT_NORMAL)),
                    Cell::from(format!("{:.2}%", ticker.change_pct)).style(Theme::flash_style(ticker.change_pct)),
                ]));
            } else {
                 rows.push(Row::new(vec![
                    Cell::from(sym).style(Style::default().fg(Theme::TEXT_DIM)),
                    Cell::from("---").style(Style::default().fg(Theme::TEXT_DIM)),
                    Cell::from("---").style(Style::default().fg(Theme::TEXT_DIM)),
                ]));
            }
        }

        let table = Table::new(rows, [
            Constraint::Percentage(40),
            Constraint::Percentage(30),
            Constraint::Percentage(30),
        ])
        .header(Row::new(vec!["TICKER", "LAST", "%CHG"]).style(Style::default().fg(Theme::TEXT_DIM)))
        .column_spacing(1);

        f.render_widget(table, inner_area);
    }
    fn handle_input(&mut self, _event: Event) -> Result<()> { Ok(()) }
}

// --- GP Panel (Graph) ---
pub struct GraphPanel { pub data: Vec<(f64, f64)> }
impl GraphPanel {
    pub fn new() -> Self {
        Self {
            data: vec![
                (0.0, 100.0), (1.0, 101.0), (2.0, 100.5), (3.0, 102.0), (4.0, 101.5),
                (5.0, 103.0), (6.0, 102.5), (7.0, 104.0), (8.0, 103.5), (9.0, 105.0),
            ],
        }
    }
}
impl Panel for GraphPanel {
    fn title(&self) -> String { "GP".to_string() }
    fn id(&self) -> String { "2".to_string() }

    fn draw(&mut self, f: &mut Frame, area: Rect, is_active: bool) {
        let inner_area = draw_panel_chrome(f, area, &self.title(), &self.id(), is_active);
        
        let datasets = vec![
            Dataset::default()
                .name("Price")
                .marker(symbols::Marker::Braille)
                .graph_type(GraphType::Line)
                .style(Style::default().fg(Theme::TEXT_BID))
                .data(&self.data),
        ];

        let chart = Chart::new(datasets)
            .x_axis(Axis::default().bounds([0.0, 10.0]).style(Style::default().fg(Theme::TEXT_DIM)))
            .y_axis(Axis::default().bounds([90.0, 110.0]).style(Style::default().fg(Theme::TEXT_DIM)));

        f.render_widget(chart, inner_area);
    }
    fn handle_input(&mut self, _event: Event) -> Result<()> { Ok(()) }
}

// --- Q Panel (Live Quote) ---
pub struct QuotePanel {
    pub state: AppState,
}
impl Panel for QuotePanel {
    fn title(&self) -> String { "Q".to_string() }
    fn id(&self) -> String { "3".to_string() }

    fn draw(&mut self, f: &mut Frame, area: Rect, is_active: bool) {
        let inner_area = draw_panel_chrome(f, area, &self.title(), &self.id(), is_active);
        
        let data = self.state.market_data.lock().unwrap();
        let btc = data.get("BTCUSDT");
        
        let (price, vol) = if let Some(t) = btc { (t.price, t.volume) } else { (0.0, 0.0) };
        
        let rows = vec![
            Row::new(vec![
                Cell::from(format!("{:.2}", price - 0.1)).style(Style::default().fg(Theme::TEXT_BID)),
                Cell::from("1.5").style(Style::default().fg(Theme::TEXT_NORMAL)),
                Cell::from(format!("{:.2}", price + 0.1)).style(Style::default().fg(Theme::TEXT_ASK)),
                Cell::from("2.0").style(Style::default().fg(Theme::TEXT_NORMAL)),
            ]),
            Row::new(vec![
                Cell::from(format!("{:.2}", price)).style(Style::default().fg(Theme::AMBER)),
                Cell::from(format!("{:.2}", vol)).style(Style::default().fg(Theme::TEXT_NORMAL)),
                Cell::from("").style(Style::default().fg(Theme::TEXT_NORMAL)),
                Cell::from("").style(Style::default().fg(Theme::TEXT_NORMAL)),
            ]),
        ];

        let table = Table::new(rows, [
            Constraint::Percentage(25),
            Constraint::Percentage(25),
            Constraint::Percentage(25),
            Constraint::Percentage(25),
        ])
        .header(Row::new(vec!["BID", "SIZE", "ASK", "SIZE"]).style(Style::default().fg(Theme::AMBER)))
        .column_spacing(1);

        f.render_widget(table, inner_area);
    }
    fn handle_input(&mut self, _event: Event) -> Result<()> { Ok(()) }
}

// --- T Panel ---
pub struct TapePanel;
impl Panel for TapePanel {
    fn title(&self) -> String { "T".to_string() }
    fn id(&self) -> String { "4".to_string() }

    fn draw(&mut self, f: &mut Frame, area: Rect, is_active: bool) {
        let inner_area = draw_panel_chrome(f, area, &self.title(), &self.id(), is_active);
        
        let rows = vec![
            Row::new(vec![
                Cell::from("10:00:01").style(Style::default().fg(Theme::TEXT_DIM)),
                Cell::from("150.05").style(Style::default().fg(Theme::TEXT_UP)),
                Cell::from("100").style(Style::default().fg(Theme::TEXT_NORMAL)),
                Cell::from("NBBO").style(Style::default().fg(Theme::AMBER)),
            ]),
        ];

        let table = Table::new(rows, [
            Constraint::Percentage(25),
            Constraint::Percentage(25),
            Constraint::Percentage(25),
            Constraint::Percentage(25),
        ])
        .header(Row::new(vec!["TIME", "PRICE", "SIZE", "EXCH"]).style(Style::default().fg(Theme::TEXT_DIM)))
        .column_spacing(1);

        f.render_widget(table, inner_area);
    }
    fn handle_input(&mut self, _event: Event) -> Result<()> { Ok(()) }
}

// --- Placeholder Panels ---
macro_rules! impl_placeholder_panel {
    ($name:ident, $title:expr, $id:expr, $content:expr) => {
        pub struct $name;
        impl Panel for $name {
            fn title(&self) -> String { $title.to_string() }
            fn id(&self) -> String { $id.to_string() }
            fn draw(&mut self, f: &mut Frame, area: Rect, is_active: bool) {
                let inner_area = draw_panel_chrome(f, area, &self.title(), &self.id(), is_active);
                let p = Paragraph::new($content).style(Style::default().fg(Theme::TEXT_NORMAL));
                f.render_widget(p, inner_area);
            }
            fn handle_input(&mut self, _event: Event) -> Result<()> { Ok(()) }
        }
    };
}

impl_placeholder_panel!(NewsPanel, "NEWS", "5", "FED PAUSES RATE HIKES...");
impl_placeholder_panel!(OrderManagementPanel, "OM", "6", "SYMBOL: AAPL\nSIDE: BUY");
impl_placeholder_panel!(QuoteRecapPanel, "QR", "7", "NET P&L: +$5,230.00");
impl_placeholder_panel!(FxGoPanel, "FXGO", "8", "EURUSD: 1.0850");
impl_placeholder_panel!(EcoPanel, "ECO", "9", "10:00 AM: PMI");
impl_placeholder_panel!(BxtPanel, "BXT", "10", "=BDP(\"AAPL\", \"PX_LAST\")");
impl_placeholder_panel!(ChatPanel, "CHAT", "11", "[Sales]: Bond issue...");
impl_placeholder_panel!(HelpPanel, "HELP", "12", "F1: HELP");
