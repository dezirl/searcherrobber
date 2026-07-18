use sqlx::SqlitePool;
use std::sync::atomic::AtomicBool;
use tokio::sync::Mutex;

pub struct AppState {
    pub db: SqlitePool,
    pub http: reqwest::Client,
    pub autopilot_running: AtomicBool,
    pub scheduler_handle: Mutex<Option<tokio::task::JoinHandle<()>>>,
}

impl AppState {
    pub fn new(db: SqlitePool) -> Self {
        Self {
            db,
            http: reqwest::Client::new(),
            autopilot_running: AtomicBool::new(false),
            scheduler_handle: Mutex::new(None),
        }
    }
}
