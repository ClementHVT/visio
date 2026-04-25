use tui::{
    Frame,
    backend::Backend,
    layout::{Alignment, Constraint, Direction, Layout},
    style::{Color, Style},
    widgets::{Block, Borders, Paragraph},
};

pub fn draw_home<B: Backend>(f: &mut Frame<B>) {
    let area = f.size();

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Percentage(20),
            Constraint::Percentage(55),
            Constraint::Percentage(25),
        ])
        .split(area);

    let welcome_block = Paragraph::new("Welcome to Visio!\n\nPress [Enter] to view categories.\nPress [q] to quit.")
        .alignment(Alignment::Center)
        .style(Style::default().fg(Color::Cyan))
        .block(Block::default().borders(Borders::ALL));

    let api_license_block = Paragraph::new("This app uses endoflife.date public API.\n\nPress [l] to view license at any point.")
        .alignment(Alignment::Center)
        .style(Style::default().fg(Color::Green))
        .block(Block::default().borders(Borders::ALL));

    f.render_widget(welcome_block, chunks[1]);
    f.render_widget(api_license_block, chunks[2]);
}