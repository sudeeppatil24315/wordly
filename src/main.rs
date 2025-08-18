mod game;
mod websocket;
mod web;

use axum::{
    extract::WebSocketUpgrade,
    http::Method,
    response::Response,
    routing::get,
    Router,
};
use tower_http::cors::{Any, CorsLayer};
use std::sync::Arc;
use tokio::net::TcpListener;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

use game::{RoomManager, DictionaryManager};
use web::AppStateInner;
use websocket::WebSocketHandler;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Initialize logging
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "wordle_multiplayer=debug,tower_http=debug".into()),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();

    tracing::info!("🎯 Starting Multiplayer Wordle server...");

    // Initialize dictionary manager with support for multiple languages and word lengths
    let dictionary = Arc::new(DictionaryManager::new()?); 
    
    tracing::info!("Dictionary loaded with stats: {:?}", dictionary.get_stats());

    // Create game components
    let room_manager = Arc::new(RoomManager::new(dictionary.clone()));
    let websocket_handler = WebSocketHandler::new(room_manager.clone(), dictionary.clone());

    // Create application state
    let app_state = Arc::new(AppStateInner {
        room_manager: room_manager.clone(),
        websocket_handler: websocket_handler.clone(),
    });

    // Build router with CORS and WebSocket support
    let cors = CorsLayer::new()
        .allow_methods([Method::GET, Method::POST])
        .allow_headers(Any)
        .allow_origin(Any);
        
    let app = Router::new()
        .route("/", get(web::serve_index))
        .route("/health", get(web::health_check))
        .route("/stats", get(web::get_stats))
        .route("/ws", get(websocket_upgrade_handler))
        .layer(cors)
        .with_state(app_state);

    // Start cleanup task
    let cleanup_room_manager = room_manager.clone();
    tokio::spawn(async move {
        let mut interval = tokio::time::interval(tokio::time::Duration::from_secs(3600)); // 1 hour
        loop {
            interval.tick().await;
            cleanup_room_manager.cleanup_old_games(24).await; // Clean up games older than 24 hours
            tracing::debug!("Cleaned up old games");
        }
    });

    // Start server
    let port = std::env::var("PORT")
        .unwrap_or_else(|_| "3000".to_string())
        .parse::<u16>()
        .expect("PORT must be a valid number");
    
    let addr = format!("0.0.0.0:{}", port);
    let listener = TcpListener::bind(&addr).await?;
    
    tracing::info!("🚀 Server running on http://{}", addr);
    tracing::info!("🎮 WebSocket endpoint: ws://{}/ws", addr);
    tracing::info!("📊 Stats endpoint: http://{}/stats", addr);
    
    axum::serve(listener, app).await?;
    Ok(())
}

/// WebSocket upgrade handler
async fn websocket_upgrade_handler(
    ws: WebSocketUpgrade,
    axum::extract::State(state): axum::extract::State<Arc<AppStateInner>>,
) -> Response {
    ws.on_upgrade(move |socket| async move {
        // Convert axum WebSocket to tokio-tungstenite compatible stream
        if let Err(e) = handle_websocket_connection(socket, state).await {
            tracing::error!("WebSocket connection error: {}", e);
        }
    })
}

/// Handle WebSocket connection
async fn handle_websocket_connection(
    socket: axum::extract::ws::WebSocket,
    state: Arc<AppStateInner>,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    use futures_util::{SinkExt, StreamExt};
    use axum::extract::ws::{Message, WebSocket};
    use uuid::Uuid;
    use serde_json;
    
    let (mut sender, mut receiver) = socket.split();
    let player_id = Uuid::new_v4();
    
    tracing::info!("New WebSocket connection established: {}", player_id);
    
    // Handle incoming messages
    while let Some(msg) = receiver.next().await {
        match msg {
            Ok(Message::Text(text)) => {
                tracing::debug!("Received message: {}", text);
                // For now, just echo back a simple response
                let response = serde_json::json!({
                    "type": "echo",
                    "message": "Server received your message",
                    "original": text
                });
                
                if let Err(e) = sender.send(Message::Text(response.to_string())).await {
                    tracing::error!("Failed to send response: {}", e);
                    break;
                }
            }
            Ok(Message::Close(_)) => {
                tracing::info!("WebSocket connection closed: {}", player_id);
                break;
            }
            Ok(Message::Ping(data)) => {
                if let Err(e) = sender.send(Message::Pong(data)).await {
                    tracing::error!("Failed to send pong: {}", e);
                    break;
                }
            }
            Ok(_) => {}
            Err(e) => {
                tracing::error!("WebSocket error: {}", e);
                break;
            }
        }
    }
    
    tracing::info!("WebSocket connection closed: {}", player_id);
    Ok(())
}

