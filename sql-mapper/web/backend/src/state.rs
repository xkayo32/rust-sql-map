use std::sync::Arc;
use tokio::sync::RwLock;
use std::collections::HashMap;
use uuid::Uuid;

use crate::models::{Connection, Mapping};

#[derive(Clone)]
pub struct AppState {
    pub connections: Arc<RwLock<HashMap<Uuid, Connection>>>,
    pub mappings: Arc<RwLock<HashMap<Uuid, Mapping>>>,
}

impl AppState {
    pub fn new() -> Self {
        Self {
            connections: Arc::new(RwLock::new(HashMap::new())),
            mappings: Arc::new(RwLock::new(HashMap::new())),
        }
    }
}