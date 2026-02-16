mod db;
mod ws;

use axum::{Router, routing::get};
use ws::{ws_handler, AppState};
use tokio::sync::broadcast;
use tracing_subscriber;

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt::init();
    
    let db = db::init_db("sqlite://synclip.db?mode=rwc").await;
    let (tx, _) = broadcast::channel(100);
    
    let state = AppState {tx, db};
    
    let app = Router::new()
        .route("/ws", get(ws_handler))
        .with_state(state);
    
    println!("Server running on 0.0.0.0:3000");
    
    axum::serve(
        tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap(),
        app,
    ).await
    .unwrap();
}
