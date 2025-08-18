use std::sync::Arc;
use tokio::sync::mpsc;
use futures_util::{SinkExt, StreamExt};
use tokio_tungstenite::{accept_async, tungstenite::Message};
use uuid::Uuid;
use serde_json;

use crate::game::{RoomManager, DictionaryManager, PlayerStatus};
use super::connection::ConnectionManager;
use super::messages::{ClientMessage, ServerMessage, WebSocketMessage};

pub struct WebSocketHandler {
    room_manager: Arc<RoomManager>,
    connection_manager: ConnectionManager,
    dictionary: Arc<DictionaryManager>,
}

impl WebSocketHandler {
    pub fn new(room_manager: Arc<RoomManager>, dictionary: Arc<DictionaryManager>) -> Self {
        Self {
            room_manager,
            connection_manager: ConnectionManager::new(),
            dictionary,
        }
    }

    pub fn get_connection_manager(&self) -> ConnectionManager {
        self.connection_manager.clone()
    }

    /// Handle a new WebSocket connection
    pub async fn handle_connection(&self, stream: tokio::net::TcpStream, player_name: String) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        let ws_stream = accept_async(stream).await?;
        let (mut ws_sender, mut ws_receiver) = ws_stream.split();
        
        let player_id = Uuid::new_v4();
        let (tx, mut rx) = mpsc::unbounded_channel::<ServerMessage>();
        
        // Add connection to manager
        self.connection_manager.add_connection(player_id, player_name.clone(), tx).await;
        
        tracing::info!("New WebSocket connection established for player: {} ({})", player_name, player_id);
        
        // Spawn task to handle outgoing messages
        let connection_manager = self.connection_manager.clone();
        let outgoing_player_id = player_id;
        tokio::spawn(async move {
            while let Some(message) = rx.recv().await {
                let json_message = match serde_json::to_string(&message) {
                    Ok(json) => json,
                    Err(e) => {
                        tracing::error!("Failed to serialize message: {}", e);
                        continue;
                    }
                };
                
                if let Err(e) = ws_sender.send(Message::Text(json_message)).await {
                    tracing::error!("Failed to send message to player {}: {}", outgoing_player_id, e);
                    break;
                }
            }
            
            tracing::info!("Outgoing message handler closed for player: {}", outgoing_player_id);
        });
        
        // Handle incoming messages
        let handler = self.clone();
        while let Some(msg) = ws_receiver.next().await {
            match msg {
                Ok(Message::Text(text)) => {
                    if let Err(e) = handler.handle_message(player_id, text).await {
                        tracing::error!("Error handling message from {}: {}", player_id, e);
                        let _ = handler.connection_manager.send_to_player(
                            &player_id,
                            ServerMessage::Error { message: e }
                        ).await;
                    }
                }
                Ok(Message::Close(_)) => {
                    tracing::info!("WebSocket connection closed for player: {}", player_id);
                    break;
                }
                Ok(_) => {
                    // Handle other message types (binary, ping, pong) if needed
                }
                Err(e) => {
                    tracing::error!("WebSocket error for player {}: {}", player_id, e);
                    break;
                }
            }
        }
        
        // Clean up connection
        if let Some(room_code) = self.connection_manager.remove_connection(&player_id).await {
            // Remove from room manager and notify other players
            let _ = self.room_manager.leave_room(&room_code, &player_id).await;
            
            let _ = self.connection_manager.broadcast_to_room(
                &room_code,
                ServerMessage::PlayerLeft {
                    player_id,
                    player_name: player_name.clone(),
                }
            ).await;
        }
        
        tracing::info!("WebSocket connection cleaned up for player: {}", player_id);
        Ok(())
    }

    /// Handle incoming client message
    async fn handle_message(&self, player_id: Uuid, message_text: String) -> Result<(), String> {
        let client_message: ClientMessage = serde_json::from_str(&message_text)
            .map_err(|e| format!("Invalid message format: {}", e))?;
        
        tracing::debug!("Received message from {}: {:?}", player_id, client_message);
        
        match client_message {
            ClientMessage::JoinRoom { room_code, player_name, settings } => {
                self.handle_join_room(player_id, room_code, player_name, settings).await
            }
            ClientMessage::StartGame => {
                self.handle_start_game(player_id).await
            }
            ClientMessage::MakeGuess { word } => {
                self.handle_make_guess(player_id, word).await
            }
            ClientMessage::LeaveRoom => {
                self.handle_leave_room(player_id).await
            }
            ClientMessage::GetGameState => {
                self.handle_get_game_state(player_id).await
            }
            ClientMessage::Ping => {
                self.connection_manager.send_to_player(&player_id, ServerMessage::Pong).await
                    .map_err(|e| format!("Failed to send pong: {}", e))
            }
        }
    }

    async fn handle_join_room(
        &self,
        player_id: Uuid,
        room_code: Option<String>,
        player_name: String,
        settings: Option<crate::game::GameSettings>,
    ) -> Result<(), String> {
        let room_code = if let Some(code) = room_code {
            // Join existing room
            self.room_manager.join_room(&code, player_name.clone()).await?;
            code
        } else {
            // Create new room
            self.room_manager.create_room(settings).await?
        };
        
        // Join the room
        let actual_player_id = self.room_manager.join_room(&room_code, player_name.clone()).await?;
        self.connection_manager.join_room(&player_id, room_code.clone()).await?;
        
        // Get current game state
        let game = self.room_manager.get_game(&room_code).await?;
        
        // Send room joined confirmation to the player
        self.connection_manager.send_to_player(
            &player_id,
            ServerMessage::RoomJoined {
                room_code: room_code.clone(),
                player_id: actual_player_id,
                game: game.clone(),
            }
        ).await?;
        
        // Notify other players
        if let Some(player) = game.players.get(&actual_player_id) {
            let _ = self.connection_manager.broadcast_to_room(
                &room_code,
                ServerMessage::PlayerJoined {
                    player: player.clone(),
                }
            ).await;
        }
        
        Ok(())
    }

    async fn handle_start_game(&self, player_id: Uuid) -> Result<(), String> {
        let room_code = self.connection_manager.get_player_room(&player_id).await
            .ok_or("Player not in a room")?;
        
        // Start the game
        self.room_manager.start_game(&room_code).await?;
        
        // Get updated game state and broadcast to room
        let game = self.room_manager.get_game(&room_code).await?;
        self.connection_manager.broadcast_to_room(
            &room_code,
            ServerMessage::GameStarted { game }
        ).await?;
        
        Ok(())
    }

    async fn handle_make_guess(&self, player_id: Uuid, word: String) -> Result<(), String> {
        let room_code = self.connection_manager.get_player_room(&player_id).await
            .ok_or("Player not in a room")?;
        let player_name = self.connection_manager.get_connection(&player_id).await
            .unwrap_or_else(|| "Unknown".to_string());
        
        // Make the guess (word validation is now done in room manager)
        let guess = self.room_manager.make_guess(
            &room_code,
            &player_id,
            &word,
        ).await?;
        
        let is_correct = guess.word == word.to_uppercase() && 
            guess.letters.iter().all(|l| l.state == crate::game::LetterState::Correct);
        
        // Broadcast the guess to all players in the room
        self.connection_manager.broadcast_to_room(
            &room_code,
            ServerMessage::PlayerGuess {
                player_id,
                player_name,
                guess: guess.clone(),
                is_correct,
            }
        ).await?;
        
        // Get updated game state and check if game is finished
        let game = self.room_manager.get_game(&room_code).await?;
        
        if game.is_game_finished() {
            let leaderboard: Vec<_> = game.get_leaderboard().into_iter().cloned().collect();
            let winner = leaderboard.iter()
                .find(|p| p.status == PlayerStatus::Won)
                .cloned();
            
            self.connection_manager.broadcast_to_room(
                &room_code,
                ServerMessage::GameFinished {
                    game: game.clone(),
                    winner,
                    leaderboard,
                }
            ).await?;
        } else {
            // Send game update
            self.connection_manager.broadcast_to_room(
                &room_code,
                ServerMessage::GameUpdate { game }
            ).await?;
        }
        
        Ok(())
    }

    async fn handle_leave_room(&self, player_id: Uuid) -> Result<(), String> {
        if let Some(room_code) = self.connection_manager.leave_room(&player_id).await {
            let player_name = self.connection_manager.get_connection(&player_id).await
                .unwrap_or_else(|| "Unknown".to_string());
            
            // Remove from room manager
            let _ = self.room_manager.leave_room(&room_code, &player_id).await;
            
            // Notify other players
            let _ = self.connection_manager.broadcast_to_room(
                &room_code,
                ServerMessage::PlayerLeft { player_id, player_name }
            ).await;
        }
        
        Ok(())
    }

    async fn handle_get_game_state(&self, player_id: Uuid) -> Result<(), String> {
        let room_code = match self.connection_manager.get_player_room(&player_id).await {
            Some(code) => code,
            None => {
                // Send stats if not in a room
                let stats = self.room_manager.get_stats().await;
                self.connection_manager.send_to_player(
                    &player_id,
                    ServerMessage::ServerStats { stats }
                ).await?;
                return Ok(());
            }
        };
        
        let game = self.room_manager.get_game(&room_code).await?;
        self.connection_manager.send_to_player(
            &player_id,
            ServerMessage::GameUpdate { game }
        ).await?;
        
        Ok(())
    }
}

impl Clone for WebSocketHandler {
    fn clone(&self) -> Self {
        Self {
            room_manager: self.room_manager.clone(),
            connection_manager: self.connection_manager.clone(),
            dictionary: self.dictionary.clone(),
        }
    }
}
