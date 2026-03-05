use serde::Deserialize;
use crate::api::api::ApiClient;
use std::time::{Duration, Instant};
use tracing::{instrument};
#[derive(Deserialize, Clone, Debug)]
pub struct Category {
    pub name: String,
    // not used for now
    pub uri: String,
}

#[derive(Deserialize, Debug)]
pub struct ApiResponse {
    pub result: Vec<Category>,
    #[serde(skip)] 
    pub response_time: Duration,
}

#[instrument(skip(api), fields(url = %format!("{}/categories", api.base_url)))]
pub async fn fetch_categories(api: &ApiClient) -> Result<ApiResponse, Box<dyn std::error::Error>> {
    let url = format!("{}/categories", api.base_url);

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