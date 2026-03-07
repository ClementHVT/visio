use std::time::Duration;
use tui::widgets::TableState;
use crate::api::api::ApiClient;
use crate::api::{
    categories::categories::{fetch_categories, Category}, 
    products_categories::products_categories::{fetch_products_categories, ProductCategory},
    product::product::{fetch_product, Product}
};
use crate::view::view::AppScreen;

// app state
pub struct App {
    pub api_client: ApiClient,
    pub current_screen: AppScreen,
    pub table_state: TableState,
    pub categories: Vec<Category>,
    pub products_categories: Vec<ProductCategory>,
    pub product: Product,
    pub response_time: Duration,
    pub should_quit: bool,
}

impl App {
    pub fn new() -> Self {
        let mut table_state = TableState::default();
        table_state.select(Some(0));
        
        Self {
            api_client: ApiClient::new(),
            current_screen: AppScreen::Home,
            table_state,
            categories: Vec::new(),
            products_categories: Vec::new(),
            product: Product {
                label: String::new(),
                category: String::new(),
                releases: Vec::new(),
            },
            response_time: Duration::from_millis(0),
            should_quit: false,
        }
    }

    // down movement
    pub fn next(&mut self) {
        let content_len = match self.current_screen {
            AppScreen::Categories => self.categories.len(),
            AppScreen::ProductsCategories => self.products_categories.len(),
            AppScreen::Product => 1,
            _ => return,
        };

        if content_len == 0 { return; }

        let i = match self.table_state.selected() {
            Some(i) => if i >= content_len - 1 { 0 } else { i + 1 },
            None => 0,
        };
        self.table_state.select(Some(i));
    }

    // up movement
    pub fn previous(&mut self) {
        let content_len = match self.current_screen {
            AppScreen::Categories => self.categories.len(),
            AppScreen::ProductsCategories => self.products_categories.len(),
            AppScreen::Product => 1,
            _ => return,
        };

        if content_len == 0 { return; }

        let i = match self.table_state.selected() {
            Some(i) => if i == 0 { content_len - 1 } else { i - 1 },
            None => 0,
        };
        self.table_state.select(Some(i));
    }

    // backwards movement
    pub fn go_back(&mut self) {
        self.current_screen = match self.current_screen {
            AppScreen::ProductsCategories => AppScreen::Categories,
            AppScreen::Categories => AppScreen::Home,
            AppScreen::Home => AppScreen::Home,
            AppScreen::Product => AppScreen::ProductsCategories,
        };
        self.table_state.select(Some(0));
    }

    // forward movement
    pub async fn on_enter(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        match self.current_screen {
            AppScreen::Home => {
                let api_data = fetch_categories(&self.api_client).await?;
                self.categories = api_data.result;
                self.response_time = api_data.response_time;
                self.current_screen = AppScreen::Categories;
                self.table_state.select(Some(0));
            }
            AppScreen::Categories => {
                if let Some(selected_index) = self.table_state.selected() {
                    let category = &self.categories[selected_index];
                    let api_data = fetch_products_categories(&self.api_client, &category.uri).await?;
                    self.products_categories = api_data.result;
                    self.response_time = api_data.response_time;
                    self.current_screen = AppScreen::ProductsCategories;
                    self.table_state.select(Some(0));
                }
            }
            AppScreen::ProductsCategories => {
                if let Some(selected_index) = self.table_state.selected() {
                    let product_category = &self.products_categories[selected_index];
                    let api_data = fetch_product(&self.api_client, &product_category.uri).await?;
                    self.product = api_data.result;
                    self.response_time = api_data.response_time;
                    self.current_screen = AppScreen::Product;
                }
            }
            _ => {}
        }
        Ok(())
    }
}