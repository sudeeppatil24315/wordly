use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use uuid::Uuid;
use chrono::{DateTime, Utc};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum LetterState {
    Correct,   // Green - correct letter in correct position
    Present,   // Yellow - correct letter but wrong position
    Absent,    // Gray - letter not in the word
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Letter {
    pub char: char,
    pub state: LetterState,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Guess {
    pub word: String,
    pub letters: Vec<Letter>,
    pub timestamp: DateTime<Utc>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum GameState {
    WaitingForPlayers,
    InProgress,
    Finished,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum PlayerStatus {
    Playing,
    Won,
    Lost,
    Disconnected,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Player {
    pub id: Uuid,
    pub name: String,
    pub guesses: Vec<Guess>,
    pub status: PlayerStatus,
    pub score: i32,
    pub total_score: i32, // Across all rounds
    pub hints_used: i32,
    pub rounds_won: i32,
    pub joined_at: DateTime<Utc>,
    pub last_active: DateTime<Utc>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Language {
    English,
    French,
}

impl Default for Language {
    fn default() -> Self {
        Language::English
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GameSettings {
    pub max_players: usize,
    pub max_guesses: usize,
    pub time_limit_per_round: u64, // seconds per round
    pub number_of_rounds: usize,
    pub word_length: usize, // 4-7 letters
    pub language: Language,
    pub hints_enabled: bool,
}

impl Default for GameSettings {
    fn default() -> Self {
        Self {
            max_players: 8,
            max_guesses: 6,
            time_limit_per_round: 120, // 2 minutes like WordleCup
            number_of_rounds: 5,
            word_length: 5,
            language: Language::English,
            hints_enabled: true,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Game {
    pub id: Uuid,
    pub room_code: String,
    pub target_word: String,
    pub players: HashMap<Uuid, Player>,
    pub state: GameState,
    pub settings: GameSettings,
    pub created_at: DateTime<Utc>,
    pub current_round_start: Option<DateTime<Utc>>,
}

impl Game {
    pub fn new(room_code: String, target_word: String, settings: GameSettings) -> Self {
        Self {
            id: Uuid::new_v4(),
            room_code,
            target_word: target_word.to_uppercase(),
            players: HashMap::new(),
            state: GameState::WaitingForPlayers,
            settings,
            created_at: Utc::now(),
            current_round_start: None,
        }
    }

    pub fn add_player(&mut self, name: String) -> Result<Uuid, String> {
        if self.players.len() >= self.settings.max_players {
            return Err("Room is full".to_string());
        }

        if self.state != GameState::WaitingForPlayers {
            return Err("Game already in progress".to_string());
        }

        let player_id = Uuid::new_v4();
        let now = Utc::now();
        let player = Player {
            id: player_id,
            name,
            guesses: Vec::new(),
            status: PlayerStatus::Playing,
            score: 0,
            total_score: 0,
            hints_used: 0,
            rounds_won: 0,
            joined_at: now,
            last_active: now,
        };

        self.players.insert(player_id, player);
        Ok(player_id)
    }

    pub fn remove_player(&mut self, player_id: &Uuid) {
        if let Some(player) = self.players.get_mut(player_id) {
            player.status = PlayerStatus::Disconnected;
        }
    }

    pub fn start_game(&mut self) -> Result<(), String> {
        if self.players.is_empty() {
            return Err("No players in the game".to_string());
        }

        if self.state != GameState::WaitingForPlayers {
            return Err("Game already started".to_string());
        }

        self.state = GameState::InProgress;
        self.current_round_start = Some(Utc::now());
        Ok(())
    }

    pub fn is_game_finished(&self) -> bool {
        let active_players = self.players.values()
            .filter(|p| p.status == PlayerStatus::Playing)
            .count();
        
        active_players == 0 || self.state == GameState::Finished
    }

    pub fn get_leaderboard(&self) -> Vec<&Player> {
        let mut players: Vec<_> = self.players.values().collect();
        players.sort_by(|a, b| {
            // Sort by status first (winners first), then by number of guesses (fewer is better), then by time
            match (&a.status, &b.status) {
                (PlayerStatus::Won, PlayerStatus::Won) => {
                    a.guesses.len().cmp(&b.guesses.len())
                        .then_with(|| a.joined_at.cmp(&b.joined_at))
                }
                (PlayerStatus::Won, _) => std::cmp::Ordering::Less,
                (_, PlayerStatus::Won) => std::cmp::Ordering::Greater,
                _ => a.guesses.len().cmp(&b.guesses.len())
                    .then_with(|| a.joined_at.cmp(&b.joined_at))
            }
        });
        players
    }
}
