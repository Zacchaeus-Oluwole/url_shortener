use crate::models::ShortUrl;
use std::{collections::HashMap, sync::Arc};
use tokio::sync::RwLock;

pub type UrlStorage = Arc<RwLock<HashMap<String, ShortUrl>>>;

pub fn create_storage() -> UrlStorage {
    Arc::new(RwLock::new(HashMap::new()))
}