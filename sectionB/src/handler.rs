use crate::models::{
    InitRequest, MessageResponse, ReserveRequest, ReserveSuccessResponse, StatusResponse,
    WaitlistResponse,
};
use crate::state::{Reservation, SharedState};
use axum::{Json, extract::State, http::StatusCode, response::IntoResponse};
use chrono::{Duration, Utc};
use uuid::Uuid;

// POST /init
pub async fn init_inventory(
    State(state): State<SharedState>,
    Json(body): Json<InitRequest>,
) -> impl IntoResponse {
    let mut s = state.lock().unwrap();
    s.inventory = body.count;
    s.reservations.clear();
    s.waitlist.clear();

    (
        StatusCode::OK,
        Json(MessageResponse {
            message: format!("Inventory set to {} ", body.count),
        }),
    )
}

//POST /reserve
pub async fn reserve(
    State(state): State<SharedState>,
    Json(body): Json<ReserveRequest>,
) -> impl IntoResponse {
    let mut s = state.lock().unwrap();
    let now = Utc::now();

    //Purge expired reservations inline
    //Real system : Background Tokio task every 30 seconds
    let expired_count = s
        .reservations
        .iter()
        .filter(|r| r.expires_at <= now)
        .count();

    if expired_count > 0 {
        s.reservations.retain(|r| r.expires_at > now);
        s.inventory += expired_count as u32;

        while s.inventory > 0 && !s.waitlist.is_empty() {
            s.waitlist.pop_front();
            s.inventory -= 1;
        }
    }

    if s.inventory > 0 {
        s.inventory -= 1;
        let reservations = Reservation {
            reservation_id: format!("res_{}", Uuid::new_v4()),
            user_id: body.user_id.clone(),
            expires_at: now + Duration::minutes(5),
        };

        let response = ReserveSuccessResponse {
            reservation_id: reservations.reservation_id.clone(),
            expires_at: reservations.expires_at,
        };

        s.reservations.push(reservations);

        (
            StatusCode::CREATED,
            Json(serde_json::to_value(response).unwrap()),
        )
    } else {
        s.waitlist.push_back(body.user_id.clone());
        let position = s.waitlist.len();
        let response = WaitlistResponse {
            message: "Sold Out, Added to waitlist".to_string(),
            waitlist_position: position,
        };

        (
            StatusCode::ACCEPTED,
            Json(serde_json::to_value(response).unwrap()),
        )
    }
}

// GET /status

pub async fn status(State(state): State<SharedState>) -> impl IntoResponse {
    let s = state.lock().unwrap();

    (
        StatusCode::OK,
        Json(StatusResponse {
            avialable_inventory: s.inventory,
            waitlist_size: s.waitlist.len(),
        }),
    )
}
