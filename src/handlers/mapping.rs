use crate::models::{Link, Url};
use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
    response::Redirect,
};
use chrono::Utc;
use sha2::{Digest, Sha256};
use url as url_crate;

use crate::state::AppState;

// will return Some(url) if the url is valid, and None if invalid
fn url_is_valid(url_str: &str) -> Option<String> {
    let url = url_str.trim();

    match url_crate::Url::parse(url) {
        Ok(url_) => {
            // if Result is OK, return string
            return Some(url_.as_str().into());
        }
        Err(_) => {
            // If Result is the error type, return none
            return None;
        }
    }
}

fn get_short_code(url_str: &str) -> String {
    let hash = Sha256::digest(url_str);
    let hex_string = hex::encode(&hash);
    let slice = &hex_string[0..8];

    slice.into()
}

pub async fn new_code(
    State(state): State<AppState>,
    Json(payload): Json<Url>,
) -> Result<Json<Link>, StatusCode> {
    let url = url_is_valid(&payload.url);

    match url {
        None => {
            return Err(StatusCode::BAD_REQUEST);
        }
        Some(_) => {}
    }

    let url_string = url.unwrap();
    let short_code_string = get_short_code(&url_string);

    let mut url_mappings = state.url_mappings.lock().unwrap();

    match url_mappings.get(&short_code_string) {
        None => {
            let new_link = Link {
                short_code: short_code_string.clone(),
                url: url_string,
                clicks: 0,
                creation_time: Utc::now(),
            };

            url_mappings.insert(short_code_string.clone(), new_link.clone());

            Ok(Json(new_link))
        }

        Some(link) => Ok(Json(link.clone())),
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
        Some(link) => Ok(Redirect::temporary(&link.url)),
        None => Err((
            StatusCode::IM_A_TEAPOT,
            Json(
                "ima tepot ima teapot i am a teaptott teapot so are you we are al teapots"
                    .to_string(),
            ),
        )),
    }
}
