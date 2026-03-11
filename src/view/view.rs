use std::time::Duration;
use tui::{
    Frame,
    backend::Backend,
    style::{Color, Style},
    widgets::{Block, Borders, Paragraph},
    widgets::TableState,
};
use crate::api::{Category, Product, ProductCategory};
use super::{
    home::draw_home,
    categories::draw_categories_screen,
    products::draw_product_categories_screen,
    product::draw_product_screen,
};

pub enum AppScreen {
    Home,
    Categories,
    ProductsCategories,
    Product,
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