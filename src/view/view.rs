// view.rs
use tui::{
    backend::Backend,
    layout::{Constraint, Direction, Layout},
    style::{Color, Style},
    widgets::{Block, Borders, Cell, Paragraph, Row, Table, TableState},
    Frame,
};
use crate::data::categories::Category;

// render the ui components
pub fn draw<B: Backend>(f: &mut Frame<B>, table_state: &mut TableState, categories: &[Category], total: u32) {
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
    f.render_stateful_widget(table, chunks[1], table_state);
}