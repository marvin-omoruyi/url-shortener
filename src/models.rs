use serde::{Deserialize, Serialize};

#[derive(Deserialize)]
pub struct Url {
    pub url: String,
}

// this is unused, but is idiomatic so ill keep it
#[derive(Serialize)]
pub struct ShortCode {
    pub code: String,
}
