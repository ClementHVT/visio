use std::time::Duration;
use tui::{
    backend::Backend,
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Style},
    widgets::{Block, Borders, Cell, Paragraph, Row, Table, TableState},
    Frame,
};
use crate::api::categories::categories::Category;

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

    // main layout
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .margin(1)
        .constraints([
            Constraint::Min(0),   
            Constraint::Length(6),
        ].as_ref())
        .split(size);

    draw_table(f, chunks[0], table_state, categories);
    draw_footer(f, chunks[1], response_time);
}

fn draw_table<B: Backend>(f: &mut Frame<B>, area: Rect, state: &mut TableState, categories: &[Category]) {
    // create table rows
    let rows: Vec<Row> = categories
        .iter()
        .map(|cat| {
            Row::new(vec![Cell::from(cat.name.as_str())])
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
        .block(Block::default().title("visio by ClementHVT").borders(Borders::ALL))
        .widths(&[Constraint::Percentage(100)]);

    f.render_stateful_widget(table, area, state);
}

fn draw_footer<B: Backend>(f: &mut Frame<B>, area: Rect, response_time: Duration) {
    // Split the footer area into two rows
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),
            Constraint::Length(3),
        ].as_ref())
        .split(area);

    let infos_text = "Use Up/Down to navigate, 'q' or Esc to quit.";
    let stats_text = format!("API Response Time: {}ms", response_time.as_millis());

    let infos_paragraph = Paragraph::new(infos_text)
        .style(Style::default().fg(Color::DarkGray))
        .block(Block::default().title("Infos").borders(Borders::ALL));

    let stats_paragraph = Paragraph::new(stats_text)
        .style(Style::default().fg(Color::DarkGray))
        .block(Block::default().title("Stats").borders(Borders::ALL));

    f.render_widget(infos_paragraph, chunks[0]);
    f.render_widget(stats_paragraph, chunks[1]);
}