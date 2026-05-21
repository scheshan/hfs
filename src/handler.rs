use axum::response::IntoResponse;
use rust_embed::{Embed};

#[derive(Embed)]
#[folder = "asset"]
struct Asset;

pub async fn favicon() -> impl IntoResponse {
    let file = Asset::get("favicon.ico").unwrap();
    file.data
}