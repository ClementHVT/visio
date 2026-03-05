use serde::Deserialize;
use crate::api::api::ApiClient;

#[derive(Deserialize, Clone, Debug)]
pub struct Category {
    pub name: String,
    pub uri: String,
}

#[derive(Deserialize, Debug)]
pub struct ApiResponse {
    pub result: Vec<Category>,
}

pub async fn fetch_categories(api: &ApiClient) -> Result<ApiResponse, Box<dyn std::error::Error>> {
    let url = format!("{}/categories", api.base_url);
    
    let response = api.client
        .get(url)
        .send()
        .await?;

    if !response.status().is_success() {
        return Err(format!("API Request failed with status: {}", response.status()).into());
    }

    let data: ApiResponse = response.json().await?;
    Ok(data)
}