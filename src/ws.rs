use axum::{
    extract::ws::{WebSocket, WebSocketUpgrade, Message},
    extract::State,
    response::IntoResponse,
};
use tokio::sync::broadcast;
use serde::{Deserialize, Serialize};
use chrono::Utc;
use sqlx::SqlitePool;

#[derive(Clone)]
pub struct AppState {
    pub tx: broadcast::Sender<ClipboardMessage>,
    pub db: SqlitePool,
}

#[derive(Serialize, Deserialize, Clone)]
pub struct ClipboardMessage {
    pub content: String,
    pub source_device: String,
}

pub async fn ws_handler(
    ws: WebSocketUpgrade,
    State(state): State<AppState>,
) -> impl IntoResponse {
    ws.on_upgrade(move |socket| handle_socket(socket, state))
}

async fn handle_socket(mut socket: WebSocket, state: AppState) {
    let mut rx = state.tx.subscribe();
    
    loop {
        tokio::select! {
            Ok(msg) = rx.recv() => {
                let text = serde_json::to_string(&msg).unwrap();
                if socket.send(Message::Text(text)).await.is_err() {
                    break;
                }
            }
            
            Some(Ok(Message::Text(text))) = socket.recv() => {
                if let Ok(msg) = serde_json::from_str::<ClipboardMessage>(&text) {
                    let now = Utc::now().to_rfc3339();
                    
                    sqlx::query(
                        "INSERT INTO clipboard_entries (content, source_device, created_at) VALUES (?, ?, ?)"
                    )
                    .bind(&msg.content)
                    .bind(&msg.source_device)
                    .bind(&now)
                    .execute(&state.db)
                    .await
                    .ok();
                    
                    let _ = state.tx.send(msg);
                }
            }
            else => break,
        }
    }
}
