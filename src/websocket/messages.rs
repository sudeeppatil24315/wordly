use serde::{Deserialize, Serialize};
use uuid::Uuid;
use crate::game::{Game, GameSettings, Guess, Player, RoomStats};

/// Messages sent from client to server
#[derive(Debug, Clone, Deserialize)]
#[serde(tag = "type", content = "data")]
pub enum ClientMessage {
    /// Join or create a room
    JoinRoom { room_code: Option<String>, player_name: String, settings: Option<GameSettings> },
    /// Start the game
    StartGame,
    /// Make a guess
    MakeGuess { word: String },
    /// Leave the current room
    LeaveRoom,
    /// Request current game state
    GetGameState,
    /// Ping to keep connection alive
    Ping,
}

/// Messages sent from server to client
#[derive(Debug, Clone, Serialize)]
#[serde(tag = "type", content = "data")]
pub enum ServerMessage {
    /// Successfully joined a room
    RoomJoined {
        room_code: String,
        player_id: Uuid,
        game: Game,
    },
    /// Game state update
    GameUpdate {
        game: Game,
    },
    /// A player made a guess
    PlayerGuess {
        player_id: Uuid,
        player_name: String,
        guess: Guess,
        is_correct: bool,
    },
    /// Player joined the room
    PlayerJoined {
        player: Player,
    },
    /// Player left the room
    PlayerLeft {
        player_id: Uuid,
        player_name: String,
    },
    /// Game started
    GameStarted {
        game: Game,
    },
    /// Game finished
    GameFinished {
        game: Game,
        winner: Option<Player>,
        leaderboard: Vec<Player>,
    },
    /// Error message
    Error {
        message: String,
    },
    /// Server statistics
    ServerStats {
        stats: RoomStats,
    },
    /// Pong response to ping
    Pong,
}

/// Wrapper for WebSocket messages with metadata
#[derive(Debug, Clone)]
pub struct WebSocketMessage {
    pub player_id: Option<Uuid>,
    pub room_code: Option<String>,
    pub message: ServerMessage,
}

impl WebSocketMessage {
    pub fn new(message: ServerMessage) -> Self {
        Self {
            player_id: None,
            room_code: None,
            message,
        }
    }

    pub fn with_player(mut self, player_id: Uuid) -> Self {
        self.player_id = Some(player_id);
        self
    }

    pub fn with_room(mut self, room_code: String) -> Self {
        self.room_code = Some(room_code);
        self
    }

    pub fn broadcast_to_room(message: ServerMessage, room_code: String) -> Self {
        Self {
            player_id: None,
            room_code: Some(room_code),
            message,
        }
    }

    pub fn send_to_player(message: ServerMessage, player_id: Uuid) -> Self {
        Self {
            player_id: Some(player_id),
            room_code: None,
            message,
        }
    }
}
