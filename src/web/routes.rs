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
    // For now, return a simple HTML page. Later we'll serve from files
    Html(r#"
    <!DOCTYPE html>
    <html>
    <head>
        <title>Multiplayer Wordle</title>
        <style>
            body { 
                font-family: Arial, sans-serif; 
                max-width: 800px; 
                margin: 0 auto; 
                padding: 20px;
                background-color: #1a1a1a;
                color: #ffffff;
            }
            .container {
                text-align: center;
            }
            .status {
                margin: 20px 0;
                padding: 10px;
                background-color: #333;
                border-radius: 5px;
            }
        </style>
    </head>
    <body>
        <div class="container">
            <h1>🎯 Multiplayer Wordle</h1>
            <p>WebSocket server is running!</p>
            <div class="status" id="status">
                Connecting...
            </div>
            <div id="test-controls" style="margin: 20px 0; display: none;">
                <button onclick="testEcho()">Test Echo</button>
                <button onclick="testPing()">Test Ping</button>
                <input type="text" id="messageInput" placeholder="Type a message..." style="margin: 0 10px; padding: 5px;">
                <button onclick="sendMessage()">Send Message</button>
            </div>
            <div id="messages" style="margin-top: 20px; text-align: left;"></div>
            <p>Frontend coming soon! 🚀</p>
        </div>
        
        <script>
            // Simple WebSocket test
            const protocol = window.location.protocol === 'https:' ? 'wss:' : 'ws:';
            const wsUrl = `${protocol}//${window.location.host}/ws`;
            
            const ws = new WebSocket(wsUrl);
            const status = document.getElementById('status');
            const testControls = document.getElementById('test-controls');
            const messages = document.getElementById('messages');
            
            function addMessage(message, type = 'info') {
                const div = document.createElement('div');
                div.textContent = `${new Date().toLocaleTimeString()}: ${message}`;
                div.style.padding = '5px';
                div.style.margin = '2px 0';
                div.style.backgroundColor = type === 'sent' ? '#2d4a5a' : type === 'received' ? '#4a5a2d' : '#333';
                div.style.borderRadius = '3px';
                messages.appendChild(div);
                messages.scrollTop = messages.scrollHeight;
            }
            
            ws.onopen = () => {
                status.textContent = '✅ WebSocket Connected!';
                status.style.backgroundColor = '#2d5a2d';
                testControls.style.display = 'block';
                addMessage('WebSocket connection established');
            };
            
            ws.onmessage = (event) => {
                addMessage(`Received: ${event.data}`, 'received');
            };
            
            ws.onclose = () => {
                status.textContent = '❌ WebSocket Disconnected';
                status.style.backgroundColor = '#5a2d2d';
                testControls.style.display = 'none';
                addMessage('WebSocket connection closed');
            };
            
            ws.onerror = () => {
                status.textContent = '⚠️ WebSocket Error';
                status.style.backgroundColor = '#5a4d2d';
                addMessage('WebSocket error occurred');
            };
            
            function testEcho() {
                const message = 'Echo test: ' + new Date().toISOString();
                ws.send(message);
                addMessage(`Sent: ${message}`, 'sent');
            }
            
            function testPing() {
                ws.send('ping');
                addMessage('Sent: ping', 'sent');
            }
            
            function sendMessage() {
                const input = document.getElementById('messageInput');
                const message = input.value.trim();
                if (message) {
                    ws.send(message);
                    addMessage(`Sent: ${message}`, 'sent');
                    input.value = '';
                }
            }
            
            // Allow Enter key to send message
            document.getElementById('messageInput').addEventListener('keypress', function(e) {
                if (e.key === 'Enter') {
                    sendMessage();
                }
            });
        </script>
    </body>
    </html>
    "#)
}

/// Get server statistics
pub async fn get_stats(State(state): State<AppState>) -> impl IntoResponse {
    let stats = state.room_manager.get_stats().await;
    Json(stats)
}
