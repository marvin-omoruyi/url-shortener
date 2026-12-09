use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

#[derive(Deserialize)]
pub struct Url {
    pub url: String,
}

// this is unused, but is idiomatic so ill keep it

// database models
#[derive(Serialize, Clone, Debug)]
pub struct Link {
    pub url: String,
    pub short_code: String,
    // counting how many times it has been clicked
    pub clicks: i64,
    pub creation_time: DateTime<Utc>,
}
