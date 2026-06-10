use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

#[derive(Deserialize)]
pub struct InitRequest {
    pub count: u32,
}

#[derive(Deserialize)]
pub struct ReserveRequest {
    pub user_id: String,
}

#[derive(Serialize)]
pub struct ReserveSuccessResponse {
    pub reservation_id: String,
    pub expires_at: DateTime<Utc>,
}

#[derive(Serialize)]
pub struct WaitlistResponse {
    pub message: String,
    pub waitlist_position: usize,
}

#[derive(Serialize)]
pub struct StatusResponse {
    pub avialable_inventory: u32,
    pub waitlist_size: usize,
}

#[derive(Serialize)]
pub struct MessageResponse {
    pub message: String,
}
