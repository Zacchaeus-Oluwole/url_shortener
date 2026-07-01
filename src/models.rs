use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct ShortUrl {
    pub code: String,
    pub original_url: String,
    pub created_at: String,
}

#[derive(Debug, Deserialize)]
pub struct CreateShortUrl {
    pub url: String,
}

#[derive(Debug, Serialize)]
pub struct ShortUrlResponse {
    pub code: String,
    pub short_url: String,
    pub original_url: String,
}