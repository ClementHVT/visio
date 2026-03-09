use serde::Deserialize;
use crate::api::api::ApiClient;
use std::time::{Duration, Instant};
use tracing::{instrument};

#[derive(Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Release {
    pub label: String,
    pub release_date: String,
    pub is_maintained: bool,
}

#[derive(Deserialize, Clone, Debug)]
pub struct Product {
    pub label: String,
    pub category: String,
    pub releases: Vec<Release>,
}

#[derive(Deserialize, Debug)]
pub struct ApiResponse {
    pub result: Product,
    #[serde(skip)] 
    pub response_time: Duration,
}

#[instrument(skip(api), fields(url = %url))]
pub async fn fetch_product(api: &ApiClient, url: &String) -> Result<ApiResponse, Box<dyn std::error::Error>> {
    // start timer
    let start = Instant::now();
    
    // send request
    let response = api.client
        .get(url)
        .send()
        .await?;

    if !response.status().is_success() {
        return Err(format!("API Request failed with status: {}", response.status()).into());
    }
    
    let mut data: ApiResponse = response.json().await?;
    
    // stop timer
    data.response_time = start.elapsed();

    Ok(data)
}