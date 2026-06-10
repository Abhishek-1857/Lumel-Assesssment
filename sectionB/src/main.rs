mod handler;
mod models;
mod state;

use axum::{
    Router,
    routing::{get, post},
};
use handler::{init_inventory, reserve, status};
use state::new_shared_state;

#[tokio::main]
async fn main() {
    let shared_state = new_shared_state();

    let app = Router::new()
        .route("/init", post(init_inventory))
        .route("/reserve", post(reserve))
        .route("/status", get(status))
        .with_state(shared_state);
    let tcp_listner = tokio::net::TcpListener::bind("0.0.0:3000").await.unwrap();

    println!("Server Running on http://localhost:3000");
    axum::serve(tcp_listner, app).await.unwrap();
}
