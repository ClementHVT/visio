mod api;
mod view;

use crossterm::{
    event::{self, DisableMouseCapture, EnableMouseCapture, Event, KeyCode},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use std::{io, time::Duration};
use tui::{backend::CrosstermBackend, widgets::TableState, Terminal};

use crate::api::api::ApiClient;
use crate::api::{categories::categories::fetch_categories, products::products::fetch_products};

use crate::view::view::AppScreen;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // create client
    let api_client = ApiClient::new();

    let mut categories = Vec::new();
    let mut products = Vec::new();
    let mut response_time = Duration::from_millis(0);

    // setup terminal
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen, EnableMouseCapture)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    let mut current_screen = AppScreen::Home;

    let mut table_state = TableState::default();
    table_state.select(Some(0));

    loop {
        // draw terminal
        terminal.draw(|f| {
            view::view::draw(
                f,
                &current_screen,
                &mut table_state,
                &categories,
                &products,
                response_time,
            )
        })?;

        // handle user input
        if event::poll(Duration::from_millis(100))? {
            if let Event::Key(key) = event::read()? {
                if key.kind == event::KeyEventKind::Press {
                    match (&current_screen, key.code) {
                        (_, KeyCode::Char('q') | KeyCode::Esc) => break,
                        (AppScreen::Home, KeyCode::Enter) => {
                            let api_data = fetch_categories(&api_client).await?;
                            categories = api_data.result;
                            response_time = api_data.response_time;
                            
                            table_state.select(Some(0));
                            current_screen = AppScreen::Categories;
                        }
                        (AppScreen::Categories, KeyCode::Enter) => {
                            if let Some(selected_index) = table_state.selected() {
                                let category = &categories[selected_index];
                                let api_data = fetch_products(&api_client, &category.uri).await?;
                                products = api_data.result;
                                response_time = api_data.response_time;
                                current_screen = AppScreen::Products;
                                table_state.select(Some(0));
                            }
                        }
                        (AppScreen::Categories, KeyCode::Up) => {
                            let i = match table_state.selected() {
                                Some(i) => {
                                    if i == 0 {
                                        categories.len() - 1
                                    } else {
                                        i - 1
                                    }
                                }
                                None => 0,
                            };
                            table_state.select(Some(i));
                        }
                        (AppScreen::Categories, KeyCode::Down) => {
                            let i = match table_state.selected() {
                                Some(i) => {
                                    if i >= categories.len() - 1 {
                                        0
                                    } else {
                                        i + 1
                                    }
                                }
                                None => 0,
                            };
                            table_state.select(Some(i));
                        }
                        (AppScreen::Products, KeyCode::Up) => {
                            let i = match table_state.selected() {
                                Some(i) => {
                                    if i == 0 {
                                        products.len() - 1
                                    } else {
                                        i - 1
                                    }
                                }
                                None => 0,
                            };
                            table_state.select(Some(i));
                        }
                        (AppScreen::Products, KeyCode::Down) => {
                            let i = match table_state.selected() {
                                Some(i) => {
                                    if i >= products.len() - 1 {
                                        0
                                    } else {
                                        i + 1
                                    }
                                }
                                None => 0,
                            };
                            table_state.select(Some(i));
                        }
                        (AppScreen::Products, KeyCode::Backspace) => {
                            current_screen = AppScreen::Categories;
                            table_state.select(Some(0));
                        }
                        (AppScreen::Categories, KeyCode::Backspace) => {
                            current_screen = AppScreen::Home;
                            table_state.select(Some(0));
                        }
                        _ => {}
                    }
                }
            }
        }
    }

    // restore terminal
    disable_raw_mode()?;
    execute!(
        terminal.backend_mut(),
        LeaveAlternateScreen,
        DisableMouseCapture
    )?;
    terminal.show_cursor()?;

    Ok(())
}