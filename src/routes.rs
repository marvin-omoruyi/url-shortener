use axum::{Router, routing::get};

pub fn app() -> Router {
    Router::new().route("/", get(health))
}

async fn health() -> &'static str {
    "o.k"
}
