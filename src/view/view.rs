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
        .constraints([Constraint::Length(3), Constraint::Min(0), Constraint::Length(3)].as_ref())
        .split(f.size());

    // create header
    let header_text = format!("Press 'q' to quit");
    let header_paragraph = Paragraph::new(header_text)
        .block(Block::default().title("Header").borders(Borders::ALL));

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
        .block(Block::default().title("Output").borders(Borders::ALL))
        .widths(&[Constraint::Percentage(100)]);

    // create footer
    let footer_text = format!("API Response Time: {}ms", response_time.as_millis());
    let footer_paragraph = Paragraph::new(footer_text)
        .style(Style::default().fg(Color::DarkGray))
        .block(Block::default().title("Stats").borders(Borders::ALL));

    // display widgets
    f.render_widget(header_paragraph, chunks[0]);
    f.render_stateful_widget(table, chunks[1], table_state);
    f.render_widget(footer_paragraph, chunks[2]);
}