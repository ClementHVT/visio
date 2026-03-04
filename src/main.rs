use reqwest::Client;
use http::{Request, Method};
use serde::Deserialize;

#[derive(Deserialize)]
struct ApiResponse {
    total: u32,
    result: Vec<Category>,
}

#[derive(Deserialize)]
struct Category {
    name: String,
    uri: String,
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = Client::new();

    let request = Request::builder()
        .method(Method::GET)
        .uri("https://endoflife.date/api/v1/categories")
        .body("")?;

    let response = client.execute(request.try_into()?).await?;
    
    let data: ApiResponse = response.json().await?;

    let categories: Vec<Category> = data.result.into_iter().map(|category| Category {
        name: category.name,
        uri: category.uri,
    }).collect();

    let total = data.total;

    println!("{}", total);
    for category in &categories {
        println!("{}", category.name);
        println!("{}", category.uri);
    }


    Ok(())
}