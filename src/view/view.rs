use std::time::Duration;
use tui::{
    Frame, 
    backend::Backend, 
    layout::{Alignment, Constraint, Direction, Layout, Rect}, 
    style::{Color, Modifier, Style}, 
    widgets::{Block, Borders, Cell, Paragraph, Row, Table, TableState}
};
use crate::api::{categories::categories::Category, product::product::Product, products_categories::{products_categories::ProductCategory}};

pub enum AppScreen {
    Home,
    Categories,
    ProductsCategories,
    Product,
}

enum TableData<'a> {
    Categories(&'a [Category]),
    ProductsCategories(&'a [ProductCategory]),
    Product(&'a Product),
}

pub fn draw<B: Backend>(
    f: &mut Frame<B>,
    current_screen: &AppScreen,
    table_state: &mut TableState,
    categories: &[Category],
    products: &[ProductCategory],
    product: &Product,
    response_time: Duration,
) {
    let size = f.size();

    // check terminal size 
    if size.width < 40 || size.height < 20 {
        let warning = Paragraph::new("Terminal too small! Please resize.")
            .style(Style::default().fg(Color::Red))
            .block(Block::default().borders(Borders::ALL).title("Warning"));
        f.render_widget(warning, size);
        return;
    }

    match current_screen {
        AppScreen::Home => draw_home(f),
        AppScreen::Categories => draw_categories_screen(f, table_state, categories, response_time),
        AppScreen::ProductsCategories => draw_product_categories_screen(f, table_state, products, response_time),
        AppScreen::Product => draw_product_screen(f, product, response_time),
    }
}

pub fn draw_home<B: Backend>(f: &mut Frame<B>) {
    let area = f.size();
    let welcome_block = Paragraph::new("Welcome to Visio!\n\nPress [Enter] to view categories.\nPress [q] to quit.")
        .alignment(Alignment::Center)
        .style(Style::default().fg(Color::Cyan))
        .block(Block::default().borders(Borders::ALL));
    
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Percentage(20),
            Constraint::Percentage(60),
            Constraint::Percentage(20),
        ])
        .split(area);

    f.render_widget(welcome_block, chunks[1]);
}

pub fn draw_categories_screen<B: Backend>(
    f: &mut Frame<B>, 
    table_state: &mut TableState, 
    categories: &[Category], 
    response_time: Duration
) {
    // main layout
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .margin(1)
        .constraints([
            Constraint::Min(0),   
            Constraint::Length(6),
        ].as_ref())
        .split(f.size());

    draw_table(f, chunks[0], table_state, TableData::Categories(categories));
    draw_footer(f, chunks[1], response_time);
}

pub fn draw_product_categories_screen<B: Backend>(
    f: &mut Frame<B>, 
    table_state: &mut TableState, 
    products_categories: &[ProductCategory], 
    response_time: Duration
) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .margin(1)
        .constraints([
            Constraint::Min(0),   
            Constraint::Length(6),
        ].as_ref())
        .split(f.size());

    draw_table(f, chunks[0], table_state, TableData::ProductsCategories(products_categories));
    draw_footer(f, chunks[1], response_time);
}

fn draw_product_screen<B: Backend>(
    f: &mut Frame<B>,
    product: &Product, 
    response_time: Duration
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

    let main_content_area = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage(60), // take 60% of full width starting left
            Constraint::Min(0),        
        ])
        .split(chunks[1])[0];


    // header 
    let product_info = format!("Product Name: {}", product.label);
    let product_paragraph = Paragraph::new(product_info)
        .style(Style::default().fg(Color::Green))
        .block(Block::default().title("Product Details - visio by ClementHVT").borders(Borders::ALL));
    f.render_widget(product_paragraph, chunks[0]);

    // table of releases
    let header_cells = ["Release", "Release Date", "Maintained"]
        .iter()
        .map(|h| Cell::from(*h).style(Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD)));
    
    let header = Row::new(header_cells)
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
        ]).style(Style::default().fg(color))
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

fn draw_table<B: Backend>(f: &mut Frame<B>, area: Rect, state: &mut TableState, data: TableData) {
    // handle data type & create rows
    let (rows, title) = match data {
        TableData::Categories(categories) => {
            let r: Vec<Row> = categories.iter()
                .map(|cat| Row::new(vec![Cell::from(cat.name.as_str())]))
                .collect();
            (r, "Categories")
        },
        TableData::ProductsCategories(products) => {
            let r: Vec<Row> = products.iter()
                .map(|prod| Row::new(vec![Cell::from(prod.label.as_str())]))
                .collect();
            (r, "Products")
        },
        TableData::Product(product) => {
            let r: Vec<Row> = vec![Row::new(vec![Cell::from(product.label.as_str())])];
            (r, "Product Details")
        },
    };

    // create table
    let table = Table::new(rows)
        .header(
            Row::new(vec!["Name"])
                .style(Style::default().fg(Color::Cyan)),
        )
        .highlight_style(Style::default().bg(Color::Yellow).fg(Color::Black))
        .highlight_symbol(">> ")
        .block(Block::default().title(format!("{} - visio by ClementHVT", title)).borders(Borders::ALL))
        .widths(&[Constraint::Percentage(100)]);

    f.render_stateful_widget(table, area, state);
}

fn draw_footer<B: Backend>(f: &mut Frame<B>, area: Rect, response_time: Duration) {
        // split the footer area into two rows
        let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),
            Constraint::Length(3),
        ].as_ref())
        .split(area);

    // create footer
    let infos_text = "Use [Up]/[Down] to navigate, [Backspace] to go back, 'q' or [Esc] to quit.";
    let stats_text = format!("API Response Time: {}ms", response_time.as_millis());

    let infos_paragraph = Paragraph::new(infos_text)
        .style(Style::default().fg(Color::DarkGray))
        .block(Block::default().title("Infos").borders(Borders::ALL));

    let stats_paragraph = Paragraph::new(stats_text)
        .style(Style::default().fg(Color::DarkGray))
        .block(Block::default().title("Stats").borders(Borders::ALL));

    // display widgets
    f.render_widget(infos_paragraph, chunks[0]);
    f.render_widget(stats_paragraph, chunks[1]);
}