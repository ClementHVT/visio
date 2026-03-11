use std::time::Duration;
use tui::{
    Frame,
    backend::Backend,
    layout::{Constraint, Direction, Layout},
    style::{Color, Modifier, Style},
    widgets::{Block, Borders, Cell, Paragraph, Row, Table},
};
use crate::api::Product;
use super::footer::draw_footer;

pub fn draw_product_screen<B: Backend>(
    f: &mut Frame<B>,
    product: &Product,
    response_time: Duration,
) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .margin(1)
        .constraints([
            Constraint::Length(3),
            Constraint::Min(0),
            Constraint::Length(6),
        ].as_ref())
        .split(f.size());

    // Restrict the table to 60% of the width
    let main_content_area = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage(60),
            Constraint::Min(0),
        ])
        .split(chunks[1])[0];

    // Header
    let product_paragraph = Paragraph::new(format!("Product Name: {}", product.label))
        .style(Style::default().fg(Color::Green))
        .block(Block::default().title("Product Details - visio by ClementHVT").borders(Borders::ALL));
    f.render_widget(product_paragraph, chunks[0]);

    // Releases table
    let header = Row::new(
        ["Release", "Release Date", "Maintained"]
            .iter()
            .map(|h| Cell::from(*h).style(Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD)))
    )
    .style(Style::default().bg(Color::Black))
    .height(1)
    .bottom_margin(1);

    let rows = product.releases.iter().map(|release| {
        let maintained_str = if release.is_maintained { "Yes" } else { "No" };
        let color = if release.is_maintained { Color::White } else { Color::DarkGray };

        Row::new(vec![
            Cell::from(release.label.clone()),
            Cell::from(release.release_date.clone()),
            Cell::from(maintained_str),
        ])
        .style(Style::default().fg(color))
    });

    let table = Table::new(rows)
        .header(header)
        .block(Block::default().borders(Borders::ALL).title("Releases"))
        .widths(&[
            Constraint::Percentage(40),
            Constraint::Percentage(35),
            Constraint::Percentage(25),
        ]);

    f.render_widget(table, main_content_area);

    draw_footer(f, chunks[2], response_time);
}