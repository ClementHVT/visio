// main.rs
mod data;
mod view;

use crossterm::{
    event::{self, DisableMouseCapture, EnableMouseCapture, Event, KeyCode},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use std::{io, time::Duration};
use tui::{backend::CrosstermBackend, widgets::TableState, Terminal};

// import our modules
use crate::data::categories::fetch_categories;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // fetch data
    let api_data = fetch_categories().await?;
    let categories = api_data.result;
    let total = api_data.total;

    // setup terminal
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen, EnableMouseCapture)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    // create table state
    let mut table_state = TableState::default();
    table_state.select(Some(0));

    loop {
        // display that
        terminal.draw(|f| view::view::draw(f, &mut table_state, &categories, total))?;

        // handle input
        if event::poll(Duration::from_millis(100))? {
            if let Event::Key(key) = event::read()? {
                match key.code {
                    KeyCode::Up => {
                        let i = match table_state.selected() {
                            Some(i) => if i == 0 { categories.len() - 1 } else { i - 1 },
                            None => 0,
                        };
                        table_state.select(Some(i));
                    }
                    KeyCode::Down => {
                        let i = match table_state.selected() {
                            Some(i) => if i >= categories.len() - 1 { 0 } else { i + 1 },
                            None => 0,
                        };
                        table_state.select(Some(i));
                    }
                    KeyCode::Char('q') | KeyCode::Esc => break,
                    _ => {}
                }
            }
        }
    }

    // restore terminal
    disable_raw_mode()?;
    execute!(terminal.backend_mut(), LeaveAlternateScreen, DisableMouseCapture)?;
    terminal.show_cursor()?;

    Ok(())
}