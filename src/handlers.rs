use nanoid;
use crate::storage::UrlStorage;
use crate::models::{CreateShortUrl, ShortUrl, ShortUrlResponse};
use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::{IntoResponse, Redirect},
    Json,
};

pub async fn create_short_url(
    State(storage): State<UrlStorage>,
    Json(payload): Json<CreateShortUrl>,
) -> Result<impl IntoResponse, StatusCode> {
    // Validate URL format. It should only accept http:// or https:// for security

    if !payload.url.starts_with("http://") && !payload.url.starts_with("https://") {
        return Err(StatusCode::BAD_REQUEST);
    }

    // Generate a unique 6-character code
    let code = nanoid::nanoid!(6);

    // Create ShortUrl struct metadata
    let short_url = ShortUrl{
        code: code.clone(),
        original_url: payload.url.clone(),
        created_at: chrono::Utc::now().to_rfc3339(),
    };

    // Store in memory (thread-safe write)
    let mut storage = storage.write().await;
    storage.insert(code.clone(), short_url);

    let response = ShortUrlResponse {
        code: code.clone(),
        short_url: format!("http://localhost:3000/{code}"),
        original_url: payload.url,
    };

    Ok((StatusCode::CREATED, Json(response)))
}

pub async fn redirect(
    State(storage): State<UrlStorage>,
    Path(code): Path<String>
) -> Result<impl IntoResponse, StatusCode> {
    let storage = storage.read().await;

    match storage.get(&code) {
        Some(short_url) => Ok(Redirect::permanent(&short_url.original_url)),
        None => Err(StatusCode::NOT_FOUND),
    }
}

pub async fn get_short_url(
    State(storage): State<UrlStorage>,
    Path(code): Path<String>,
) -> Result<impl IntoResponse, StatusCode> {
    let storage = storage.read().await;

    match storage.get(&code) {
        Some(short_url) => {
            let response = ShortUrlResponse{
                code: code.clone(),
                short_url: format!("http://localhost:3000/{}", short_url.code),
                original_url: short_url.original_url.clone(),
            };
            Ok(Json(response))
        }
        None => Err(StatusCode::NOT_FOUND)
    }
}

pub async fn list_urls(
    State(storage): State<UrlStorage>,
) -> Json<Vec<ShortUrlResponse>> {
    let storage = storage.read().await;

    let urls = storage
        .values()
        .map(|short_url| ShortUrlResponse{
            code: short_url.code.clone(),
            short_url: format!("http://localhost:3000/{}", short_url.code),
            original_url: short_url.original_url.clone(),
        })
        .collect();

    Json(urls)
}