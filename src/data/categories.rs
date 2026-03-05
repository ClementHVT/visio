// categories.rs
use serde::Deserialize;
use reqwest::Client;

// create data structures
#[derive(Deserialize, Clone)]
pub struct Category {
    pub name: String,
    pub uri: String,
}

#[derive(Deserialize)]
pub struct ApiResponse {
    pub total: u32,
    pub result: Vec<Category>,
}

// fetch data from api
pub async fn fetch_categories() -> Result<ApiResponse, Box<dyn std::error::Error>> {
    let client = Client::new();
    let response = client
        .get("https://endoflife.date/api/v1/categories")
        .send()
        .await?;
    
    let data: ApiResponse = response.json().await?;
    Ok(data)
}