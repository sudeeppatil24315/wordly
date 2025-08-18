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
    use axum::extract::ws::Message;
    use uuid::Uuid;
    use serde_json;
    use websocket::messages::{ClientMessage, ServerMessage};
    
    let (mut sender, mut receiver) = socket.split();
    let player_id = Uuid::new_v4();
    let mut current_room: Option<String> = None;
    
    tracing::info!("New WebSocket connection established: {}", player_id);
    
    // Send welcome message
    let welcome = ServerMessage::RoomJoined {
        room_code: "WELCOME".to_string(),
        player_id,
        game: game::Game::new("TEMP".to_string(), "HELLO".to_string(), game::GameSettings::default()),
    };
    
    if let Ok(welcome_json) = serde_json::to_string(&welcome) {
        let _ = sender.send(Message::Text(welcome_json)).await;
    }
    
    // Handle incoming messages
    while let Some(msg) = receiver.next().await {
        match msg {
            Ok(Message::Text(text)) => {
                tracing::debug!("Received message from {}: {}", player_id, text);
                
                // Parse client message
                let response = match serde_json::from_str::<ClientMessage>(&text) {
                    Ok(client_msg) => {
                        match handle_client_message(client_msg, &player_id, &mut current_room, &state).await {
                            Ok(server_msg) => server_msg,
                            Err(e) => ServerMessage::Error { message: e },
                        }
                    }
                    Err(_) => {
                        // Try to handle as raw text for testing
                        ServerMessage::Error {
                            message: format!("Invalid message format. Send JSON like: {{\"type\": \"JoinRoom\", \"data\": {{\"room_code\": null, \"player_name\": \"Player1\", \"settings\": null}}}}"),
                        }
                    }
                };
                
                // Send response
                if let Ok(response_json) = serde_json::to_string(&response) {
                    if let Err(e) = sender.send(Message::Text(response_json)).await {
                        tracing::error!("Failed to send response: {}", e);
                        break;
                    }
                }
            }
            Ok(Message::Close(_)) => {
                tracing::info!("WebSocket connection closed: {}", player_id);
                // Clean up player from room
                if let Some(room_code) = &current_room {
                    let _ = state.room_manager.leave_room(room_code, &player_id).await;
                }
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
    
    // Clean up on disconnect
    if let Some(room_code) = &current_room {
        let _ = state.room_manager.leave_room(&room_code, &player_id).await;
    }
    
    tracing::info!("WebSocket connection closed: {}", player_id);
    Ok(())
}

/// Handle individual client messages
async fn handle_client_message(
    message: websocket::messages::ClientMessage,
    player_id: &uuid::Uuid,
    current_room: &mut Option<String>,
    state: &Arc<AppStateInner>,
) -> Result<websocket::messages::ServerMessage, String> {
    use websocket::messages::{ClientMessage, ServerMessage};
    
    match message {
        ClientMessage::JoinRoom { room_code, player_name, settings } => {
            let room_code = if let Some(code) = room_code {
                // Join existing room
                match state.room_manager.join_room(&code, player_name).await {
                    Ok(_) => {
                        *current_room = Some(code.clone());
                        code
                    }
                    Err(e) => return Ok(ServerMessage::Error { message: e }),
                }
            } else {
                // Create new room
                match state.room_manager.create_room(settings).await {
                    Ok(code) => {
                        match state.room_manager.join_room(&code, player_name).await {
                            Ok(_) => {
                                *current_room = Some(code.clone());
                                code
                            }
                            Err(e) => return Ok(ServerMessage::Error { message: e }),
                        }
                    }
                    Err(e) => return Ok(ServerMessage::Error { message: e }),
                }
            };
            
            // Get game state
            match state.room_manager.get_game(&room_code).await {
                Ok(game) => Ok(ServerMessage::RoomJoined {
                    room_code: room_code.clone(),
                    player_id: *player_id,
                    game,
                }),
                Err(e) => Ok(ServerMessage::Error { message: e }),
            }
        }
        
        ClientMessage::StartGame => {
            if let Some(room_code) = current_room {
                match state.room_manager.start_game(room_code).await {
                    Ok(_) => {
                        match state.room_manager.get_game(room_code).await {
                            Ok(game) => Ok(ServerMessage::GameStarted { game }),
                            Err(e) => Ok(ServerMessage::Error { message: e }),
                        }
                    }
                    Err(e) => Ok(ServerMessage::Error { message: e }),
                }
            } else {
                Ok(ServerMessage::Error { message: "Not in a room".to_string() })
            }
        }
        
        ClientMessage::MakeGuess { word } => {
            if let Some(room_code) = current_room {
                match state.room_manager.make_guess(room_code, player_id, &word).await {
                    Ok(guess) => {
                        // Check if it's correct
                        let is_correct = guess.letters.iter().all(|l| l.state == game::LetterState::Correct);
                        
                        Ok(ServerMessage::PlayerGuess {
                            player_id: *player_id,
                            player_name: "Player".to_string(), // TODO: Get actual player name
                            guess,
                            is_correct,
                        })
                    }
                    Err(e) => Ok(ServerMessage::Error { message: e }),
                }
            } else {
                Ok(ServerMessage::Error { message: "Not in a room".to_string() })
            }
        }
        
        ClientMessage::GetGameState => {
            if let Some(room_code) = current_room {
                match state.room_manager.get_game(room_code).await {
                    Ok(game) => Ok(ServerMessage::GameUpdate { game }),
                    Err(e) => Ok(ServerMessage::Error { message: e }),
                }
            } else {
                Ok(ServerMessage::Error { message: "Not in a room".to_string() })
            }
        }
        
        ClientMessage::LeaveRoom => {
            if let Some(room_code) = current_room {
                let _ = state.room_manager.leave_room(room_code, player_id).await;
                *current_room = None;
                Ok(ServerMessage::PlayerLeft {
                    player_id: *player_id,
                    player_name: "Player".to_string(),
                })
            } else {
                Ok(ServerMessage::Error { message: "Not in a room".to_string() })
            }
        }
        
        ClientMessage::Ping => {
            Ok(ServerMessage::Pong)
        }
    }
}

