use super::types::*;
use super::dictionary::DictionaryManager;
use rand::Rng;
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;
use uuid::Uuid;

pub type GameRooms = Arc<RwLock<HashMap<String, Game>>>;

pub struct RoomManager {
    rooms: GameRooms,
    dictionary: Arc<DictionaryManager>,
}

impl RoomManager {
    pub fn new(dictionary: Arc<DictionaryManager>) -> Self {
        Self {
            rooms: Arc::new(RwLock::new(HashMap::new())),
            dictionary,
        }
    }

    /// Generate a unique room code
    fn generate_room_code() -> String {
        let mut rng = rand::thread_rng();
        let chars = "ABCDEFGHIJKLMNOPQRSTUVWXYZ";
        let chars: Vec<char> = chars.chars().collect();
        
        (0..4)
            .map(|_| chars[rng.gen_range(0..chars.len())])
            .collect()
    }

    /// Create a new game room
    pub async fn create_room(&self, settings: Option<GameSettings>) -> Result<String, String> {
        let settings = settings.unwrap_or_default();
        
        // Get a random word from the dictionary based on game settings
        let target_word = self.dictionary.get_random_word(settings.language, settings.word_length)
            .ok_or("Failed to get random word")?;
        
        let mut rooms = self.rooms.write().await;
        
        // Generate unique room code
        let mut room_code;
        loop {
            room_code = Self::generate_room_code();
            if !rooms.contains_key(&room_code) {
                break;
            }
        }

        let game = Game::new(room_code.clone(), target_word, settings);
        rooms.insert(room_code.clone(), game);
        
        Ok(room_code)
    }

    /// Join an existing room
    pub async fn join_room(&self, room_code: &str, player_name: String) -> Result<Uuid, String> {
        let mut rooms = self.rooms.write().await;
        let game = rooms.get_mut(room_code)
            .ok_or("Room not found")?;

        game.add_player(player_name)
    }

    /// Leave a room
    pub async fn leave_room(&self, room_code: &str, player_id: &Uuid) -> Result<(), String> {
        let mut rooms = self.rooms.write().await;
        let game = rooms.get_mut(room_code)
            .ok_or("Room not found")?;

        game.remove_player(player_id);
        
        // Clean up empty rooms
        let active_players = game.players.values()
            .filter(|p| p.status != PlayerStatus::Disconnected)
            .count();
            
        if active_players == 0 {
            rooms.remove(room_code);
        }

        Ok(())
    }

    /// Start a game in a room
    pub async fn start_game(&self, room_code: &str) -> Result<(), String> {
        let mut rooms = self.rooms.write().await;
        let game = rooms.get_mut(room_code)
            .ok_or("Room not found")?;

        game.start_game()
    }

    /// Make a guess in a game
    pub async fn make_guess(
        &self,
        room_code: &str,
        player_id: &Uuid,
        guess: &str,
    ) -> Result<Guess, String> {
        let mut rooms = self.rooms.write().await;
        let game = rooms.get_mut(room_code)
            .ok_or("Room not found")?;

        // Validate the guess using the dictionary
        let is_valid_word = self.dictionary.is_valid_word(guess, game.settings.language, game.settings.word_length);
        if !is_valid_word {
            return Err("Invalid word".to_string());
        }

        WordleEngine::process_guess(game, player_id, guess)
    }

    /// Get current game state
    pub async fn get_game(&self, room_code: &str) -> Result<Game, String> {
        let rooms = self.rooms.read().await;
        let game = rooms.get(room_code)
            .ok_or("Room not found")?;

        Ok(game.clone())
    }

    /// Get all active rooms (for admin/debugging)
    pub async fn get_all_rooms(&self) -> HashMap<String, Game> {
        self.rooms.read().await.clone()
    }

    /// Clean up finished games older than specified duration
    pub async fn cleanup_old_games(&self, max_age_hours: i64) {
        let mut rooms = self.rooms.write().await;
        let cutoff = chrono::Utc::now() - chrono::Duration::hours(max_age_hours);
        
        rooms.retain(|_, game| {
            if game.state == GameState::Finished && game.created_at < cutoff {
                false
            } else {
                true
            }
        });
    }

    /// Get room statistics
    pub async fn get_stats(&self) -> RoomStats {
        let rooms = self.rooms.read().await;
        let mut stats = RoomStats::default();
        
        for game in rooms.values() {
            stats.total_rooms += 1;
            stats.total_players += game.players.len();
            
            match game.state {
                GameState::WaitingForPlayers => stats.waiting_rooms += 1,
                GameState::InProgress => stats.active_games += 1,
                GameState::Finished => stats.finished_games += 1,
            }
        }
        
        stats
    }
}

#[derive(Debug, Default, Clone, serde::Serialize)]
pub struct RoomStats {
    pub total_rooms: usize,
    pub total_players: usize,
    pub waiting_rooms: usize,
    pub active_games: usize,
    pub finished_games: usize,
}

use super::logic::WordleEngine;
