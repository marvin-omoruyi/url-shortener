use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use sha2::{Digest, Sha256};

use crate::state::AppState;

pub async fn new_code(
    State(state): State<AppState>,
    Path(url): Path<String>,
) -> (StatusCode, Json<String>) {
    let hash = Sha256::digest(&url);
    let hex_str = hex::encode(&hash);
    let short_code = &hex_str[0..8];

    let mut url_mappings = state.url_mappings.lock().unwrap();

    match url_mappings.get(short_code) {
        None => {
            url_mappings.insert(short_code.to_string(), url);

            (
                StatusCode::CREATED,
                Json("short code created: ".to_string() + short_code),
            )
        }

        Some(_) => (
            StatusCode::CONFLICT,
            Json("short code already exists: ".to_string() + short_code),
        ),
    }
}
