use axum::{
    extract::State,
    http::StatusCode,
    response::{Html, IntoResponse},
    Json,
};
use std::sync::Arc;

use crate::{
    game::RoomManager,
    websocket::WebSocketHandler,
};

pub type AppState = Arc<AppStateInner>;

pub struct AppStateInner {
    pub room_manager: Arc<RoomManager>,
    pub websocket_handler: WebSocketHandler,
}

/// Health check endpoint
pub async fn health_check() -> impl IntoResponse {
    (StatusCode::OK, "OK")
}

/// Serve the main HTML page
pub async fn serve_index() -> impl IntoResponse {
    match tokio::fs::read_to_string("static/index.html").await {
        Ok(content) => Html(content),
        Err(_) => {
            // Fallback if static file doesn't exist
            Html(r#"<!DOCTYPE html>
<html><head><title>Wordle Multiplayer</title></head>
<body>
<h1>Wordle Multiplayer Server</h1>
<p>Game frontend is loading...</p>
<p>Make sure static/index.html exists for the full game experience.</p>
</body></html>"#.to_string())
        }
    }
}

/// Get server statistics
pub async fn get_stats(State(state): State<AppState>) -> impl IntoResponse {
    let stats = state.room_manager.get_stats().await;
    Json(stats)
}
