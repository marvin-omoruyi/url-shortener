use std::collections::HashMap;
use std::sync::{Arc, Mutex};

#[derive(Clone)]
pub struct AppState {
    // we use a hashmap for now, as an in memeroy choice
    pub url_mappings: Arc<Mutex<HashMap<String, String>>>,
}

impl AppState {
    pub fn new() -> Self {
        AppState {
            url_mappings: Arc::new(Mutex::new(HashMap::<String, String>::new())),
        }
    }
}
