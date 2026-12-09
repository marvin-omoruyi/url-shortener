// custom error types, because why not

use std::{error::Error, fmt};

use axum::{
    Json,
    http::StatusCode,
    response::{IntoResponse, Response},
};

#[derive(Debug)]
pub enum AppError {
    MalformedUrl { url: String },
    WrongShortCodeLength { expected: u32, got: usize },
    NonExistentShortCode { short_code: String },
}

// implements Error so that AppError is an actual Rust error
impl Error for AppError {}

// must implement fmt::Display for Error
impl fmt::Display for AppError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AppError::MalformedUrl { url } => write!(f, "Url is malformed. You sent `{url}`"),
            AppError::WrongShortCodeLength { expected, got } => {
                write!(
                    f,
                    "Short code must be {expected} digits long. Received {got} digit long code."
                )
            }
            AppError::NonExistentShortCode { short_code } => write!(
                f,
                "you've turned me into a teapot. i hope you and your non-existent short code are happy :( : {short_code}"
            ),
        }
    }
}

// implementing IntoRespose so that it can be returned by Axum endpoints
impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        // match every error to the respective status code
        // calling to_string is possible, since we implemented fmt::Display     :D

        let self_string = self.to_string();

        let (status, msg) = match &self {
            AppError::MalformedUrl { url: _ } => (StatusCode::BAD_REQUEST, self_string),
            AppError::WrongShortCodeLength {
                expected: _,
                got: _,
            } => (StatusCode::BAD_REQUEST, self_string),
            AppError::NonExistentShortCode { short_code: _ } => {
                (StatusCode::BAD_REQUEST, self_string)
            }
        };

        (status, Json(msg)).into_response()
    }
}
