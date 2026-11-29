use crate::models::Url;
use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
    response::Redirect,
};
use sha2::{Digest, Sha256};

use crate::state::AppState;

pub async fn new_code(
    State(state): State<AppState>,
    Json(payload): Json<Url>,
) -> (StatusCode, Json<String>) {
    let hash = Sha256::digest(&payload.url);
    let hex_str = hex::encode(&hash);
    let short_code = &hex_str[0..8];

    let mut url_mappings = state.url_mappings.lock().unwrap();

    match url_mappings.get(short_code) {
        None => {
            url_mappings.insert(short_code.to_string(), payload.url);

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

// if short_code corresponds to a real url, redirect
// else return a 418 (ima teapot)
pub async fn redirect(
    State(app_state): State<AppState>,
    Path(short_code): Path<String>,
) -> Result<Redirect, (StatusCode, Json<String>)> {
    // making sure the short code is 8 chars long, since thats all we allow
    if short_code.len() != 8 {
        return Err((
            StatusCode::NOT_ACCEPTABLE,
            Json("short code must be 8 characters long".to_string()),
        ));
    }

    let url_mappings = app_state.url_mappings.lock().unwrap();

    match url_mappings.get(&short_code) {
        Some(url) => Ok(Redirect::temporary(url)),
        None => Err((
            StatusCode::IM_A_TEAPOT,
            Json(
                "ima tepot ima teapot i am a teaptott teapot so are you we are al teapots"
                    .to_string(),
            ),
        )),
    }
}
