use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::{mpsc, RwLock};
use uuid::Uuid;
use futures_util::stream::SplitSink;
use futures_util::SinkExt;
use tokio_tungstenite::{WebSocketStream, tungstenite::Message};

use super::messages::{ServerMessage, WebSocketMessage};

pub type WebSocketSender = SplitSink<WebSocketStream<hyper::upgrade::Upgraded>, Message>;

/// Represents a connected player
#[derive(Debug)]
pub struct Connection {
    pub player_id: Uuid,
    pub room_code: Option<String>,
    pub player_name: String,
    pub sender: mpsc::UnboundedSender<ServerMessage>,
}

/// Manages all WebSocket connections
#[derive(Debug, Clone)]
pub struct ConnectionManager {
    connections: Arc<RwLock<HashMap<Uuid, Connection>>>,
    room_players: Arc<RwLock<HashMap<String, Vec<Uuid>>>>,
}

impl ConnectionManager {
    pub fn new() -> Self {
        Self {
            connections: Arc::new(RwLock::new(HashMap::new())),
            room_players: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    /// Add a new connection
    pub async fn add_connection(
        &self,
        player_id: Uuid,
        player_name: String,
        sender: mpsc::UnboundedSender<ServerMessage>,
    ) {
        let connection = Connection {
            player_id,
            room_code: None,
            player_name,
            sender,
        };

        let mut connections = self.connections.write().await;
        connections.insert(player_id, connection);
        
        tracing::info!("Added connection for player: {}", player_id);
    }

    /// Remove a connection
    pub async fn remove_connection(&self, player_id: &Uuid) -> Option<String> {
        let mut connections = self.connections.write().await;
        let room_code = connections.get(player_id)?.room_code.clone();
        
        connections.remove(player_id);
        
        // Remove from room if they were in one
        if let Some(ref room) = room_code {
            let mut room_players = self.room_players.write().await;
            if let Some(players) = room_players.get_mut(room) {
                players.retain(|id| id != player_id);
                if players.is_empty() {
                    room_players.remove(room);
                }
            }
        }
        
        tracing::info!("Removed connection for player: {}", player_id);
        room_code
    }

    /// Join a player to a room
    pub async fn join_room(&self, player_id: &Uuid, room_code: String) -> Result<(), String> {
        let mut connections = self.connections.write().await;
        let connection = connections.get_mut(player_id)
            .ok_or("Connection not found")?;
        
        // Leave current room if in one
        if let Some(current_room) = &connection.room_code {
            self.leave_room_internal(player_id, current_room).await;
        }
        
        connection.room_code = Some(room_code.clone());
        
        // Add to room players list
        let mut room_players = self.room_players.write().await;
        room_players.entry(room_code).or_insert_with(Vec::new).push(*player_id);
        
        Ok(())
    }

    /// Leave a room
    pub async fn leave_room(&self, player_id: &Uuid) -> Option<String> {
        let mut connections = self.connections.write().await;
        let connection = connections.get_mut(player_id)?;
        let room_code = connection.room_code.take();
        
        if let Some(ref room) = room_code {
            self.leave_room_internal(player_id, room).await;
        }
        
        room_code
    }

    async fn leave_room_internal(&self, player_id: &Uuid, room_code: &str) {
        let mut room_players = self.room_players.write().await;
        if let Some(players) = room_players.get_mut(room_code) {
            players.retain(|id| id != player_id);
            if players.is_empty() {
                room_players.remove(room_code);
            }
        }
    }

    /// Send a message to a specific player
    pub async fn send_to_player(&self, player_id: &Uuid, message: ServerMessage) -> Result<(), String> {
        let connections = self.connections.read().await;
        let connection = connections.get(player_id)
            .ok_or("Player not connected")?;
        
        connection.sender.send(message)
            .map_err(|_| "Failed to send message to player")?;
        
        Ok(())
    }

    /// Broadcast a message to all players in a room
    pub async fn broadcast_to_room(&self, room_code: &str, message: ServerMessage) -> Result<usize, String> {
        let room_players = self.room_players.read().await;
        let player_ids = room_players.get(room_code)
            .ok_or("Room not found")?.clone();
        
        drop(room_players);
        
        let connections = self.connections.read().await;
        let mut sent_count = 0;
        
        for player_id in player_ids {
            if let Some(connection) = connections.get(&player_id) {
                if connection.sender.send(message.clone()).is_ok() {
                    sent_count += 1;
                }
            }
        }
        
        Ok(sent_count)
    }

    /// Broadcast a message to all connected players
    pub async fn broadcast_to_all(&self, message: ServerMessage) -> usize {
        let connections = self.connections.read().await;
        let mut sent_count = 0;
        
        for connection in connections.values() {
            if connection.sender.send(message.clone()).is_ok() {
                sent_count += 1;
            }
        }
        
        sent_count
    }

    /// Get all players in a room
    pub async fn get_room_players(&self, room_code: &str) -> Vec<(Uuid, String)> {
        let room_players = self.room_players.read().await;
        let player_ids = match room_players.get(room_code) {
            Some(ids) => ids.clone(),
            None => return Vec::new(),
        };
        
        drop(room_players);
        
        let connections = self.connections.read().await;
        player_ids.iter()
            .filter_map(|id| {
                connections.get(id).map(|conn| (*id, conn.player_name.clone()))
            })
            .collect()
    }

    /// Get connection count
    pub async fn connection_count(&self) -> usize {
        self.connections.read().await.len()
    }

    /// Get active room count
    pub async fn room_count(&self) -> usize {
        self.room_players.read().await.len()
    }

    /// Get a connection by player ID
    pub async fn get_connection(&self, player_id: &Uuid) -> Option<String> {
        let connections = self.connections.read().await;
        connections.get(player_id).map(|c| c.player_name.clone())
    }

    /// Get room code for a player
    pub async fn get_player_room(&self, player_id: &Uuid) -> Option<String> {
        let connections = self.connections.read().await;
        connections.get(player_id)?.room_code.clone()
    }

    /// Process a WebSocket message with routing
    pub async fn handle_message(&self, ws_message: WebSocketMessage) -> Result<(), String> {
        match (ws_message.player_id, ws_message.room_code) {
            (Some(player_id), None) => {
                self.send_to_player(&player_id, ws_message.message).await
            }
            (None, Some(room_code)) => {
                self.broadcast_to_room(&room_code, ws_message.message).await?;
                Ok(())
            }
            (None, None) => {
                self.broadcast_to_all(ws_message.message).await;
                Ok(())
            }
            (Some(_), Some(_)) => {
                Err("Message cannot have both player_id and room_code".to_string())
            }
        }
    }
}
