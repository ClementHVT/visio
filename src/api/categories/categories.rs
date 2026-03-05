use serde::Deserialize;
use crate::api::api::ApiClient;
use std::time::{Duration, Instant};
use tracing::{info, instrument};
#[derive(Deserialize, Clone, Debug)]
pub struct Category {
    pub name: String,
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

    let start = Instant::now();
    
    let response = api.client
        .get(url)
        .send()
        .await?;

    if !response.status().is_success() {
        return Err(format!("API Request failed with status: {}", response.status()).into());
    }
    
    let mut data: ApiResponse = response.json().await?;

    data.response_time = start.elapsed();

    info!(
        duration_ms = data.response_time.as_millis(), 
        count = data.result.len(),
        "Successfully fetched categories"
    );

    Ok(data)
}