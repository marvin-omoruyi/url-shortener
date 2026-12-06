use axum::{
    Router,
    http::StatusCode,
    routing::{get, post},
};

use crate::handlers::*;
use crate::state::AppState;

pub fn app(app_state: AppState) -> Router {
    Router::new()
        .route("/", get(root))
        .route("/health", get(health))
        .route("/shorten", post(mapping::new_code)) // url in json payload
        .route("/{code}", get(mapping::redirect))
        .with_state(app_state)
}

async fn root() -> &'static str {
    "use POST on /shorten (with a JSON body { url: xyz.com }) to generate short codes"
}

async fn health() -> StatusCode {
    StatusCode::OK
}
