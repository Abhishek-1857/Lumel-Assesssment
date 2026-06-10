// data is stored in memory for this exercise, Using Arc with Mutex for threadsafety and concurrency.
use chrono::{DateTime, Utc};
use std::collections::VecDeque;
use std::sync::{Arc, Mutex};

#[derive(Clone)]
pub struct Reservation {
    pub reservation_id: String,
    pub user_id: String,
    pub expires_at: DateTime<Utc>,
}

pub struct AppState {
    pub inventory: u32,
    pub reservations: Vec<Reservation>,
    pub waitlist: VecDeque<String>,
}

pub type SharedState = Arc<Mutex<AppState>>;

pub fn new_shared_state() -> SharedState {
    Arc::new(Mutex::new(AppState {
        inventory: 0,
        reservations: Vec::new(),
        waitlist: VecDeque::new(),
    }))
}
