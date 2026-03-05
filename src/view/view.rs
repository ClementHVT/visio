use std::time::Duration;
use tui::{
    backend::Backend,
    layout::{Constraint, Direction, Layout},
    style::{Color, Style},
    widgets::{Block, Borders, Cell, Paragraph, Row, Table, TableState},
    Frame,
};
use crate::api::categories::categories::Category;

// render the ui components
pub fn draw<B: Backend>(f: &mut Frame<B>, table_state: &mut TableState, categories: &[Category], response_time: Duration) {
    const VERSION: &str = env!("CARGO_PKG_VERSION");
    let size = f.size();

    // check terminal size
    if size.width < 40 || size.height < 20 {
        let warning = Paragraph::new("Terminal too small! Please resize.")
            .style(Style::default().fg(Color::Red))
            .block(Block::default().borders(Borders::ALL).title("Warning"));
        f.render_widget(warning, size);
        return;
    }

    // create layout
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .margin(1)
        .constraints([Constraint::Min(0),Constraint::Length(3), Constraint::Length(3)].as_ref())
        .split(f.size());

    // create table rows
    let rows: Vec<Row> = categories
        .iter()
        .map(|cat| {
            Row::new(vec![
                Cell::from(cat.name.as_str()),
            ])
        })
        .collect();

    // create table
    let table = Table::new(rows)
        .header(
            Row::new(vec!["Name"])
                .style(Style::default().fg(Color::Cyan)),
        )
        .highlight_style(Style::default().bg(Color::Yellow).fg(Color::Black))
        .highlight_symbol(">> ")
        .block(Block::default().title(format!("visio by ClementHVT - v{}", VERSION)).borders(Borders::ALL))
        .widths(&[Constraint::Percentage(100)]);

    // create footer
    let infos_text = format!("Use Up/Down to navigate, 'q' or Esc to quit.");
    let stats_text = format!("API Response Time: {}ms", response_time.as_millis());

    let infos_paragraph = Paragraph::new(infos_text)
        .style(Style::default().fg(Color::DarkGray))
        .block(Block::default().title("Infos").borders(Borders::ALL));

    let stats_paragraph = Paragraph::new(stats_text)
        .style(Style::default().fg(Color::DarkGray))
        .block(Block::default().title("Stats").borders(Borders::ALL));

    // display widgets
    f.render_stateful_widget(table, chunks[0], table_state);
    f.render_widget(infos_paragraph, chunks[1]);
    f.render_widget(stats_paragraph, chunks[2]);
}