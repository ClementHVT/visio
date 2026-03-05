use reqwest::{Client, ClientBuilder};
use std::time::Duration;

pub struct ApiClient {
    pub(crate) client: Client,
    pub(crate) base_url: &'static str,
}

impl ApiClient {
    pub fn new() -> Self {
        let client = ClientBuilder::new()
            .timeout(Duration::from_secs(10))
            .connect_timeout(Duration::from_secs(3))
            // Reusing this client is key for performance
            .build()
            .expect("Failed to initialize reqwest client");

        Self {
            client,
            base_url: "https://endoflife.date/api/v1",
        }
    }
}