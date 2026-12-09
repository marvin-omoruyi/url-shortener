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

use crate::error::AppError;
use crate::state::AppState;

// will return Some(url) if the url is valid, and None if invalid
fn url_is_valid(url_str: &str) -> bool {
    match url_crate::Url::parse(url_str) {
        Ok(_) => true,
        Err(_) => false,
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
) -> Result<(StatusCode, Json<Link>), AppError> {
    let url_string_untrimmed = payload.url;
    let url_string = url_string_untrimmed.trim().to_string();

    let url_valid = url_is_valid(&url_string);

    // invalid url means malformed in this context
    if !url_valid {
        return Err(AppError::MalformedUrl { url: url_string });
    }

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

            Ok((StatusCode::CREATED, Json(new_link)))
        }

        Some(link) => Err(AppError::ShortCodeClash {
            short_code: link.short_code.clone(),
        }),
    }
}

// if short_code corresponds to a real url, redirect
// otherwise, AppError >:)
pub async fn redirect(
    State(app_state): State<AppState>,
    Path(short_code): Path<String>,
) -> Result<Redirect, AppError> {
    // making sure the short code is 8 chars long, since thats all we allow
    if short_code.len() != 8 {
        return Err(AppError::WrongShortCodeLength {
            expected: 8,
            got: short_code.len(),
        });
    }

    let mut url_mappings = app_state.url_mappings.lock().unwrap();
    let link = url_mappings.get_mut(&short_code);

    match link {
        Some(link) => {
            link.clicks += 1;
            Ok(Redirect::temporary(&link.url))
        }
        None => Err(AppError::NonExistentShortCode { short_code }),
    }
}
