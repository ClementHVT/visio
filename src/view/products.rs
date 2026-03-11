use std::time::Duration;
use tui::{
    Frame,
    backend::Backend,
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    widgets::{Block, Borders, Cell, Row, Table, TableState},
};
use crate::api::ProductCategory;
use super::footer::draw_footer;

pub fn draw_product_categories_screen<B: Backend>(
    f: &mut Frame<B>,
    table_state: &mut TableState,
    products_categories: &[ProductCategory],
    response_time: Duration,
) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .margin(1)
        .constraints([
            Constraint::Min(0),
            Constraint::Length(6),
        ].as_ref())
        .split(f.size());

    draw_products_table(f, chunks[0], table_state, products_categories);
    draw_footer(f, chunks[1], response_time);
}

fn draw_products_table<B: Backend>(
    f: &mut Frame<B>,
    area: Rect,
    state: &mut TableState,
    products: &[ProductCategory],
) {
    let rows: Vec<Row> = products
        .iter()
        .map(|prod| Row::new(vec![Cell::from(prod.label.as_str())]))
        .collect();

    let table = Table::new(rows)
        .header(
            Row::new(vec!["Name"])
                .style(Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD)),
        )
        .highlight_style(Style::default().bg(Color::Yellow).fg(Color::Black))
        .highlight_symbol(">> ")
        .block(Block::default().title("Products - visio by ClementHVT").borders(Borders::ALL))
        .widths(&[Constraint::Percentage(100)]);

    f.render_stateful_widget(table, area, state);
}