use std::time::Duration;
use tui::{
    Frame,
    backend::Backend,
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Style},
    widgets::{Block, Borders, Paragraph},
};

pub fn draw_footer<B: Backend>(f: &mut Frame<B>, area: Rect, response_time: Duration) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),
            Constraint::Length(3),
        ].as_ref())
        .split(area);

    let infos_text = "Use [Up]/[Down] to navigate, [Backspace] to go back, 'q' or [Esc] to quit.";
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