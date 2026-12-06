use crate::models::{ShortCode, Url};
use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
    response::Redirect,
};
use sha2::{Digest, Sha256};
use url as url_crate;

use crate::state::AppState;

pub async fn new_code(
    State(state): State<AppState>,
    Json(payload): Json<Url>,
) -> Result<Json<ShortCode>, StatusCode> {
    let url_str = &payload.url;
    let url = url_str.trim();

    let url_is_valid = url_crate::Url::parse(url).is_ok();
    match url_is_valid {
        true => {
            // URL is valid
            println!("url '{}' is valid", url)
        }
        false => {
            // URL is invalid
            return Err(StatusCode::BAD_REQUEST);
        }
    }

    let hash = Sha256::digest(url);
    let hex_str = hex::encode(&hash);
    let short_code_str = &hex_str[0..8];

    let short_code = ShortCode {
        code: short_code_str.to_string(),
    };

    let mut url_mappings = state.url_mappings.lock().unwrap();

    match url_mappings.get(short_code_str) {
        None => {
            url_mappings.insert(short_code_str.to_string(), url.into());

            Ok(Json(short_code))
        }

        Some(_) => Ok(Json(short_code)),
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
