use crossterm::{
    event::{self, DisableMouseCapture, EnableMouseCapture, Event, KeyCode},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use reqwest::Client;
use serde::Deserialize;
use std::{io, time::Duration};
use tui::{
    backend::CrosstermBackend,
    layout::{Constraint, Direction, Layout},
    style::{Color, Style},
    widgets::{Block, Borders, Cell, Paragraph, Row, Table, TableState},
    Terminal,
};

// create data structures
#[derive(Deserialize)]
struct ApiResponse {
    total: u32,
    result: Vec<Category>,
}

#[derive(Deserialize)]
struct Category {
    name: String,
    uri: String,
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // create api client
    let client = Client::new();

    // fetch data
    let response = client
        .get("https://endoflife.date/api/v1/categories")
        .send()
        .await?;
    
    let data: ApiResponse = response.json().await?;
    
    // map data into structs
    let categories: Vec<Category> = data.result.into_iter().map(|category| Category {
        name: category.name,
        uri: category.uri,
    }).collect();

    let total = data.total;

    // setup terminal
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen, EnableMouseCapture)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    let mut table_state: TableState = TableState::default();


    loop {
        // draw ui
        terminal.draw(|f| {
            // create layout
            let chunks = Layout::default()
                .direction(Direction::Vertical)
                .margin(1)
                .constraints([Constraint::Length(3), Constraint::Min(0)].as_ref())
                .split(f.size());

            // create header
            let header_text = format!("Total: {} | Press 'q' to quit", total);
            let header_paragraph = Paragraph::new(header_text)
                .block(Block::default().title("Header").borders(Borders::ALL));

            // create table rows
            let rows: Vec<Row> = categories
                .iter()
                .map(|cat| {
                    Row::new(vec![
                        Cell::from(cat.name.as_str()),
                        Cell::from(cat.uri.as_str()),
                    ])
                })
                .collect();

            // create table
            let table = Table::new(rows)
                .header(
                    Row::new(vec!["Name", "URI"])
                        .style(Style::default().fg(Color::Cyan)),
                )
                .highlight_style(Style::default().bg(Color::Yellow).fg(Color::Black))
                .highlight_symbol(">> ")
                .block(Block::default().title("Output").borders(Borders::ALL))
                .widths(&[Constraint::Percentage(25), Constraint::Percentage(70)]);

            // display widgets
            f.render_widget(header_paragraph, chunks[0]);
            f.render_stateful_widget(table, chunks[1], &mut table_state);
        })?;

        // handle input
        if event::poll(Duration::from_millis(100))? {
            if let Event::Key(key) = event::read()? {
                match key.code {
                    KeyCode::Up => {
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
                    KeyCode::Down => {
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
                    KeyCode::Char('q') | KeyCode::Esc => break,
                    _ => {}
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