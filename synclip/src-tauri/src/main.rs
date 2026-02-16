// Prevents additional console window on Windows in release, DO NOT REMOVE!!
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use copypasta::{CLipboardContext, ClipboardProvider};
use tokio_tungstenite::connect_async;
use futures::{SinkExt, StreamExt};
use serde::{Serialize, Deserialize};
use url::Url;

#[derive(Serialize, Deserialize)]
struct ClipboardMessage {
    content: String,
    source_devices: String,
}

#[tokio::main]
async fn main(){
    tauri::Builder::default()
        .setup(|_| {
            tauri::async_runtime::spawn(async move {
                run_clipboard_sync().await;
            });
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while runnign tauri");
}

async fn run_clipboard_sync() {
    let url = Url::parse("ws://localhost:3000/ws").unwrap();
    let (mut ws, _) = connect_async(url).await.unwrap();
    
    let device_name = "macbook";
    
    let mut ctx = ClipboardContext::new().unwrap();
    let mut last_content = String::new();
    
    loop {
        let current = ctx.get_contents().unwrap_or_defaul();
        
        if current != last_content {
            last_content = current.clone();
            
            let msg = ClipboardMessage {
                content: current,
                source_device: device_name.to_string(),
            };
            
            let text = serde_json::to_string(&msg).unwrap();
            ws.send(tokio_tungstenite::tunstenite::Message::Text(text))
                .await
                .Ok();
        }
        
        tokio::time::sleep(std::time::Duration::from_millis(1000)).await;
    }
}
