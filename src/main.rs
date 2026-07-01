mod models;
mod storage;
mod handlers;

use axum::{
    routing::{get, post},
    Router,
};
use handlers::{create_short_url, get_short_url, list_urls, redirect};
use storage::create_storage;
use tower_http::cors::CorsLayer;

#[tokio::main]
async fn main() {

    let storage = create_storage();
    let app = Router::new()
        .route("/", post(create_short_url))
        .route("/urls", get(list_urls))
        .route("/{code}", get(get_short_url))
        .route("/r/{code}", get(redirect))
        .layer(CorsLayer::permissive())
        .with_state(storage);

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();

    println!("Server running on http:/0.0.0.0:3000");
    println!("Create short URL: POST http://localhost:3000/");
    println!("Redirect: GET http://localhost:3000/r/<code>");

    axum::serve(listener, app).await.unwrap();
    
}
