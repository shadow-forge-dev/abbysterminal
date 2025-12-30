use anyhow::Result;
use ratatui::{
    backend::CrosstermBackend,
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph},
    Frame, Terminal,
};
use std::io;
use crossterm::{
    event::{self, DisableMouseCapture, EnableMouseCapture, Event, KeyCode},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use chrono::Local;

pub mod panels;
pub use panels::*;

// --- Bloomberg Theme System ---
pub struct Theme;

impl Theme {
    // Core Colors
    pub const BG: Color = Color::Rgb(0, 0, 0);           // Pure Black
    pub const AMBER: Color = Color::Rgb(255, 176, 0);    // Bloomberg Amber (Classic)
    pub const TEXT_NORMAL: Color = Color::White;         // Standard Text
    pub const TEXT_DIM: Color = Color::Rgb(128, 128, 128); // Inactive/Dim
    
    // Market Data Colors - Backgrounds
    pub const BG_UP: Color = Color::Rgb(0, 100, 0);      // Dark Green Background
    pub const BG_DOWN: Color = Color::Rgb(100, 0, 0);    // Dark Red Background
    pub const BG_UP_BRIGHT: Color = Color::Rgb(0, 255, 0); // Bright Green (Flash)
    pub const BG_DOWN_BRIGHT: Color = Color::Rgb(255, 0, 0); // Bright Red (Flash)

    // Market Data Colors - Text
    pub const TEXT_UP: Color = Color::Rgb(0, 255, 0);    // Green Text
    pub const TEXT_DOWN: Color = Color::Rgb(255, 0, 0);  // Red Text
    pub const TEXT_BID: Color = Color::Rgb(0, 191, 255); // Deep Sky Blue
    pub const TEXT_ASK: Color = Color::Rgb(220, 20, 60); // Crimson

    // UI Elements
    pub const BORDER_ACTIVE: Color = Color::Rgb(255, 176, 0); // Amber Border
    pub const BORDER_INACTIVE: Color = Color::Rgb(64, 64, 64); // Dark Grey Border
    
    // Styles
    pub fn header_style() -> Style {
        Style::default().fg(Self::BG).bg(Self::AMBER).add_modifier(Modifier::BOLD)
    }
    
    pub fn data_style(val: f64) -> Style {
        if val > 0.0 {
            Style::default().fg(Self::TEXT_UP)
        } else if val < 0.0 {
            Style::default().fg(Self::TEXT_DOWN)
        } else {
            Style::default().fg(Self::TEXT_NORMAL)
        }
    }

    pub fn flash_style(val: f64) -> Style {
        if val > 0.0 {
            Style::default().fg(Self::BG).bg(Self::BG_UP_BRIGHT).add_modifier(Modifier::BOLD)
        } else if val < 0.0 {
            Style::default().fg(Self::TEXT_NORMAL).bg(Self::BG_DOWN_BRIGHT).add_modifier(Modifier::BOLD)
        } else {
            Style::default()
        }
    }
}

// --- Panel Trait ---
pub trait Panel {
    fn draw(&mut self, f: &mut Frame, area: Rect, is_active: bool);
    fn handle_input(&mut self, event: Event) -> Result<()>;
    fn title(&self) -> String;
    fn id(&self) -> String; // e.g., "1", "2"
}

// --- Window Manager ---
pub struct WindowManager {
    panels: Vec<Box<dyn Panel>>,
    active_panel_index: usize,
    command_buffer: String,
}

impl WindowManager {
    pub fn new() -> Self {
        Self {
            panels: Vec::new(),
            active_panel_index: 0,
            command_buffer: String::new(),
        }
    }

    pub fn add_panel(&mut self, panel: Box<dyn Panel>) {
        self.panels.push(panel);
    }

    pub fn draw(&mut self, f: &mut Frame) {
        let size = f.area();
        
        // Bloomberg Layout:
        // 1. Top Status Bar (Time, Connection)
        // 2. Main Grid (Panels)
        // 3. Bottom Command Line
        
        let chunks = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Length(1),  // Status Bar
                Constraint::Min(0),     // Main Grid
                Constraint::Length(3),  // Command Line
            ])
            .split(size);

        self.draw_status_bar(f, chunks[0]);
        self.draw_grid(f, chunks[1]);
        self.draw_command_line(f, chunks[2]);
    }

    fn draw_status_bar(&self, f: &mut Frame, area: Rect) {
        let time = Local::now().format("%H:%M:%S %d-%b-%Y").to_string();
        let status = format!("ABYSS TERMINAL | CONN: OK | {}", time);
        let p = Paragraph::new(status)
            .style(Style::default().fg(Theme::AMBER).bg(Theme::BG));
        f.render_widget(p, area);
    }

    fn draw_grid(&mut self, f: &mut Frame, area: Rect) {
        // 2x2 Grid for the "Quad"
        let vert_chunks = Layout::default()
            .direction(Direction::Vertical)
            .constraints([Constraint::Percentage(50), Constraint::Percentage(50)])
            .split(area);

        let top_row = Layout::default()
            .direction(Direction::Horizontal)
            .constraints([Constraint::Percentage(50), Constraint::Percentage(50)])
            .split(vert_chunks[0]);

        let bot_row = Layout::default()
            .direction(Direction::Horizontal)
            .constraints([Constraint::Percentage(50), Constraint::Percentage(50)])
            .split(vert_chunks[1]);

        let grid_areas = vec![top_row[0], top_row[1], bot_row[0], bot_row[1]];

        for (i, panel) in self.panels.iter_mut().enumerate() {
            if i < grid_areas.len() {
                panel.draw(f, grid_areas[i], i == self.active_panel_index);
            }
        }
    }

    fn draw_command_line(&self, f: &mut Frame, area: Rect) {
        let block = Block::default()
            .borders(Borders::TOP)
            .border_style(Style::default().fg(Theme::AMBER));
            
        let text = vec![
            Line::from(vec![
                Span::styled("COMMAND > ", Style::default().fg(Theme::AMBER).add_modifier(Modifier::BOLD)),
                Span::styled(&self.command_buffer, Style::default().fg(Theme::TEXT_NORMAL)),
                Span::styled("█", Style::default().fg(Theme::AMBER).add_modifier(Modifier::SLOW_BLINK)), // Cursor
            ])
        ];
        
        let p = Paragraph::new(text).block(block);
        f.render_widget(p, area);
    }
}

// --- TUI Engine ---
pub struct TuiEngine {
    terminal: Terminal<CrosstermBackend<io::Stdout>>,
    pub wm: WindowManager,
}

impl TuiEngine {
    pub fn new() -> Result<Self> {
        enable_raw_mode()?;
        let mut stdout = io::stdout();
        execute!(stdout, EnterAlternateScreen, EnableMouseCapture)?;
        let backend = CrosstermBackend::new(stdout);
        let terminal = Terminal::new(backend)?;

        Ok(Self {
            terminal,
            wm: WindowManager::new(),
        })
    }

    pub fn draw(&mut self) -> Result<()> {
        self.terminal.draw(|f| {
            self.wm.draw(f);
        })?;
        Ok(())
    }

    pub fn cleanup(&mut self) -> Result<()> {
        disable_raw_mode()?;
        execute!(
            self.terminal.backend_mut(),
            LeaveAlternateScreen,
            DisableMouseCapture
        )?;
        self.terminal.show_cursor()?;
        Ok(())
    }
}
