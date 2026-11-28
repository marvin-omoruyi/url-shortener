use std::collections::HashMap;
use std::sync::{Arc, Mutex};

pub struct AppState {
    url_mappings: Arc<Mutex<HashMap<String, String>>>,
}

impl AppState {
    pub fn new() -> Self {
        AppState {
            url_mappings: Arc::new(Mutex::new(HashMap::<String, String>::new())),
        }
    }
}
