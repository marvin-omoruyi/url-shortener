use axum::{
    Router,
    routing::{get, post},
};

use crate::handlers::*;
use crate::state::AppState;

pub fn app(app_state: AppState) -> Router {
    Router::new()
        .route("/", get(root))
        .route("/health", get(health))
        .route("/shorten/{url}", post(mapping::new_code))
        .with_state(app_state)
}

async fn root() -> &'static str {
    "POST /shorten/{url} to generate short codes"
}

async fn health() -> &'static str {
    "o.k"
}
