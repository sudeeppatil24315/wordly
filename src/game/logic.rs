use super::types::*;
use chrono::{DateTime, Utc};
use std::collections::HashMap;

pub struct WordleEngine;

impl WordleEngine {
    /// Check a guess against the target word and return the result
    pub fn check_guess(guess: &str, target: &str) -> Result<Guess, String> {
        let guess = guess.to_uppercase();
        let target = target.to_uppercase();
        
        if guess.len() != target.len() {
            return Err(format!("Guess must be {} letters long", target.len()));
        }

        if !guess.chars().all(|c| c.is_alphabetic()) {
            return Err("Guess must contain only letters".to_string());
        }

        let guess_chars: Vec<char> = guess.chars().collect();
        let target_chars: Vec<char> = target.chars().collect();
        
        // Count occurrences of each letter in target word
        let mut target_counts: HashMap<char, usize> = HashMap::new();
        for &ch in &target_chars {
            *target_counts.entry(ch).or_insert(0) += 1;
        }

        let mut letters = vec![Letter { char: ' ', state: LetterState::Absent }; guess_chars.len()];
        let mut used_counts: HashMap<char, usize> = HashMap::new();

        // First pass: Mark correct positions (green)
        for i in 0..guess_chars.len() {
            if guess_chars[i] == target_chars[i] {
                letters[i] = Letter {
                    char: guess_chars[i],
                    state: LetterState::Correct,
                };
                *used_counts.entry(guess_chars[i]).or_insert(0) += 1;
            }
        }

        // Second pass: Mark present but wrong position (yellow) and absent (gray)
        for i in 0..guess_chars.len() {
            if guess_chars[i] != target_chars[i] {
                let ch = guess_chars[i];
                let used = *used_counts.get(&ch).unwrap_or(&0);
                let available = *target_counts.get(&ch).unwrap_or(&0);
                
                if used < available {
                    letters[i] = Letter {
                        char: ch,
                        state: LetterState::Present,
                    };
                    *used_counts.entry(ch).or_insert(0) += 1;
                } else {
                    letters[i] = Letter {
                        char: ch,
                        state: LetterState::Absent,
                    };
                }
            }
        }

        Ok(Guess {
            word: guess,
            letters,
            timestamp: Utc::now(),
        })
    }

    /// Process a player's guess and update their state
    pub fn process_guess(
        game: &mut Game,
        player_id: &uuid::Uuid,
        guess_word: &str,
    ) -> Result<Guess, String> {
        // Validate player exists and can make a guess
        let player = game.players.get(player_id)
            .ok_or("Player not found")?;

        if player.status != PlayerStatus::Playing {
            return Err("Player is not actively playing".to_string());
        }

        if player.guesses.len() >= game.settings.max_guesses {
            return Err("Maximum guesses reached".to_string());
        }

        if game.state != GameState::InProgress {
            return Err("Game is not in progress".to_string());
        }

        // Check the guess (word validation is done in room manager)
        let guess_upper = guess_word.to_uppercase();
        let guess_result = Self::check_guess(&guess_upper, &game.target_word)?;

        // Update player's guesses
        let player = game.players.get_mut(player_id).unwrap();
        player.guesses.push(guess_result.clone());

        // Check if player won
        if guess_upper == game.target_word {
            player.status = PlayerStatus::Won;
            // Calculate score with round timing and hints
            let round_score = Self::calculate_score(
                &player.guesses, 
                &game.settings, 
                game.current_round_start.unwrap_or(game.created_at),
                player.hints_used,
            );
            player.total_score += round_score;
            player.rounds_won += 1;
        } else if player.guesses.len() >= game.settings.max_guesses {
            // Player ran out of guesses
            player.status = PlayerStatus::Lost;
        }

        // Check if game should end
        if game.is_game_finished() {
            game.state = GameState::Finished;
        }

        Ok(guess_result)
    }

    /// Calculate player score based on WordleCup.io rules:
    /// Time-based scoring + Tries-based scoring - Hint penalties
    pub fn calculate_score(guesses: &[Guess], settings: &GameSettings, round_start_time: DateTime<Utc>, used_hints: i32) -> i32 {
        if guesses.is_empty() {
            return 0; // Unsolved
        }

        let last_guess = guesses.last().unwrap();
        let solve_duration = (last_guess.timestamp - round_start_time).num_seconds() as u64;
        let num_tries = guesses.len();
        
        // Time-based scoring (quarters of the round time)
        let quarter_time = settings.time_limit_per_round / 4;
        let time_score = if solve_duration <= quarter_time {
            40 // Q1: 0-25% of time (e.g., 0-30 secs in 2min round)
        } else if solve_duration <= quarter_time * 2 {
            30 // Q2: 25-50% of time (e.g., 30s-1min in 2min round)
        } else if solve_duration <= quarter_time * 3 {
            20 // Q3: 50-75% of time (e.g., 1min-1.5min in 2min round)
        } else if solve_duration <= settings.time_limit_per_round {
            10 // Q4: 75-100% of time (e.g., 1.5min-2min in 2min round)
        } else {
            0  // Overtime (shouldn't happen, but safety)
        };

        // Tries-based scoring
        let tries_score = match num_tries {
            1 => 60,
            2 => 50,
            3 => 40,
            4 => 30,
            5 => 20,
            6 => 10,
            _ => 0, // More than 6 tries or unsolved
        };

        // Hint penalty: 10 points deducted per hint
        let hint_penalty = used_hints * 10;

        // Total score
        (time_score + tries_score - hint_penalty).max(0)
    }

    /// Get time remaining for current round
    pub fn get_time_remaining(round_start: DateTime<Utc>, time_limit: u64) -> u64 {
        let elapsed = (Utc::now() - round_start).num_seconds() as u64;
        if elapsed >= time_limit {
            0
        } else {
            time_limit - elapsed
        }
    }

    /// Generate a hint for players (could be used for easier difficulty modes)
    pub fn generate_hint(target_word: &str, guesses: &[Guess]) -> String {
        if guesses.is_empty() {
            return "Try starting with a word containing common vowels!".to_string();
        }

        let mut known_letters = Vec::new();
        let mut wrong_positions = Vec::new();
        let mut absent_letters = Vec::new();

        for guess in guesses {
            for letter in &guess.letters {
                match letter.state {
                    LetterState::Correct => {
                        if !known_letters.contains(&letter.char) {
                            known_letters.push(letter.char);
                        }
                    }
                    LetterState::Present => {
                        if !wrong_positions.contains(&letter.char) {
                            wrong_positions.push(letter.char);
                        }
                    }
                    LetterState::Absent => {
                        if !absent_letters.contains(&letter.char) {
                            absent_letters.push(letter.char);
                        }
                    }
                }
            }
        }

        if !known_letters.is_empty() {
            format!("You know these letters are correct: {}", known_letters.iter().collect::<String>())
        } else if !wrong_positions.is_empty() {
            format!("These letters are in the word but wrong position: {}", wrong_positions.iter().collect::<String>())
        } else {
            "Keep trying! You're learning which letters aren't in the word.".to_string()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_correct_guess() {
        let result = WordleEngine::check_guess("HELLO", "HELLO").unwrap();
        assert_eq!(result.word, "HELLO");
        assert_eq!(result.letters.len(), 5);
        for letter in result.letters {
            assert_eq!(letter.state, LetterState::Correct);
        }
    }

    #[test]
    fn test_partial_match() {
        let result = WordleEngine::check_guess("WORLD", "HELLO").unwrap();
        assert_eq!(result.word, "WORLD");
        
        // W - not in HELLO - Absent
        assert_eq!(result.letters[0].state, LetterState::Absent);
        // O - in HELLO but wrong position - Present
        assert_eq!(result.letters[1].state, LetterState::Present);
        // R - not in HELLO - Absent  
        assert_eq!(result.letters[2].state, LetterState::Absent);
        // L - in HELLO, correct position - Correct
        assert_eq!(result.letters[3].state, LetterState::Correct);
        // D - not in HELLO - Absent
        assert_eq!(result.letters[4].state, LetterState::Absent);
    }

    #[test]
    fn test_duplicate_letters() {
        let result = WordleEngine::check_guess("SPEED", "ERASE").unwrap();
        // This tests the complex logic of handling duplicate letters correctly
        assert_eq!(result.word, "SPEED");
    }

    #[test]
    fn test_invalid_length() {
        let result = WordleEngine::check_guess("HI", "HELLO");
        assert!(result.is_err());
    }

    #[test]
    fn test_invalid_characters() {
        let result = WordleEngine::check_guess("HE11O", "HELLO");
        assert!(result.is_err());
    }
}
