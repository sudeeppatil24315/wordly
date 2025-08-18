use super::types::Language;
use std::collections::HashMap;
use std::path::Path;
use rand::Rng;

pub struct DictionaryManager {
    // Map: (Language, word_length) -> Vec<word>
    dictionaries: HashMap<(Language, usize), Vec<String>>,
}

impl DictionaryManager {
    pub fn new() -> Result<Self, Box<dyn std::error::Error>> {
        let mut manager = Self {
            dictionaries: HashMap::new(),
        };
        
        manager.load_all_dictionaries()?;
        Ok(manager)
    }

    /// Load all dictionaries from files
    fn load_all_dictionaries(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        // Load English words (existing)
        let english_5 = Self::load_word_list("words/answers.txt")?;
        self.dictionaries.insert((Language::English, 5), english_5);

        // Load English valid guesses (existing)  
        let english_5_valid = Self::load_word_list("words/valid_guesses.txt")?;
        // For now, use same list for answers and valid guesses
        
        // Load French dictionaries
        for length in 4..=7 {
            let path = format!("words/french/{}_letters.txt", length);
            if Path::new(&path).exists() {
                let words = Self::load_word_list(&path)?;
                self.dictionaries.insert((Language::French, length), words);
            }
        }

        // Generate additional English word lengths from the base 5-letter list
        // This is a simplified approach - in production you'd have proper dictionaries
        if let Some(base_words) = self.dictionaries.get(&(Language::English, 5)) {
            // Create 4-letter words by truncating some 5-letter words
            let mut words_4: Vec<String> = base_words.iter()
                .filter(|w| w.len() >= 4)
                .map(|w| w.chars().take(4).collect::<String>())
                .collect();
            words_4.dedup();
            words_4.retain(|w| w.len() == 4);
            if !words_4.is_empty() {
                self.dictionaries.insert((Language::English, 4), words_4);
            }

            // For 6 and 7 letter words, we'd need proper dictionaries
            // For now, let's create some basic ones
            let words_6 = vec![
                "ABSURD".to_string(), "ACCESS".to_string(), "ACCORD".to_string(), 
                "ACROSS".to_string(), "ACTION".to_string(), "ACTIVE".to_string(),
                "ACTUAL".to_string(), "ADJUST".to_string(), "ADVICE".to_string(),
                "AFFAIR".to_string(), "AFFECT".to_string(), "AFFORD".to_string(),
                "AFRAID".to_string(), "AGENCY".to_string(), "AGENDA".to_string(),
                "AGREED".to_string(), "AHEAD".to_string(), "ANIMAL".to_string(),
                "ANNUAL".to_string(), "ANSWER".to_string(), "ANYONE".to_string(),
                "ANYWAY".to_string(), "APPEAR".to_string(), "AROUND".to_string(),
                "ARRIVE".to_string(), "ARTIST".to_string(), "ASSUME".to_string(),
                "ATTACK".to_string(), "AUGUST".to_string(), "AUTHOR".to_string(),
                "AUTUMN".to_string(), "AVENUE".to_string(), "AWAKE".to_string(),
            ];
            self.dictionaries.insert((Language::English, 6), words_6);

            let words_7 = vec![
                "ABANDON".to_string(), "ABILITY".to_string(), "ABSENCE".to_string(),
                "ACADEMY".to_string(), "ACCOUNT".to_string(), "ACHIEVE".to_string(),
                "ADDRESS".to_string(), "ADVANCE".to_string(), "ADVISED".to_string(),
                "AGAINST".to_string(), "AIRPORT".to_string(), "ALREADY".to_string(),
                "ANCIENT".to_string(), "ANOTHER".to_string(), "ANXIETY".to_string(),
                "ANYBODY".to_string(), "APPROVE".to_string(), "ARRANGE".to_string(),
                "ARTICLE".to_string(), "ATTRACT".to_string(), "AVERAGE".to_string(),
                "BALANCE".to_string(), "BATTERY".to_string(), "BEDROOM".to_string(),
                "BENEFIT".to_string(), "BIOLOGY".to_string(), "BROTHER".to_string(),
                "CABINET".to_string(), "CAPITAL".to_string(), "CAPTAIN".to_string(),
                "CAREFUL".to_string(), "CEILING".to_string(), "CENTRAL".to_string(),
            ];
            self.dictionaries.insert((Language::English, 7), words_7);
        }

        tracing::info!("Loaded dictionaries: {:?}", 
            self.dictionaries.keys().collect::<Vec<_>>());
        
        Ok(())
    }

    /// Load words from a file
    fn load_word_list(path: &str) -> Result<Vec<String>, Box<dyn std::error::Error>> {
        let content = std::fs::read_to_string(path)?;
        let words: Vec<String> = content
            .lines()
            .map(|line| line.trim().to_uppercase())
            .filter(|line| !line.is_empty())
            .collect();
        Ok(words)
    }

    /// Get a random word for the given language and length
    pub fn get_random_word(&self, language: Language, word_length: usize) -> Option<String> {
        let words = self.dictionaries.get(&(language, word_length))?;
        if words.is_empty() {
            return None;
        }
        
        let mut rng = rand::thread_rng();
        let index = rng.gen_range(0..words.len());
        Some(words[index].clone())
    }

    /// Get all valid words for the given language and length (for guess validation)
    pub fn get_valid_words(&self, language: Language, word_length: usize) -> Vec<String> {
        self.dictionaries.get(&(language, word_length))
            .cloned()
            .unwrap_or_default()
    }

    /// Check if a word is valid for the given language and length
    pub fn is_valid_word(&self, word: &str, language: Language, word_length: usize) -> bool {
        let word_upper = word.to_uppercase();
        if let Some(words) = self.dictionaries.get(&(language, word_length)) {
            words.contains(&word_upper)
        } else {
            false
        }
    }

    /// Get statistics about loaded dictionaries
    pub fn get_stats(&self) -> HashMap<(Language, usize), usize> {
        self.dictionaries.iter()
            .map(|((lang, len), words)| ((*lang, *len), words.len()))
            .collect()
    }

    /// Get supported word lengths for a language
    pub fn get_supported_lengths(&self, language: Language) -> Vec<usize> {
        let mut lengths: Vec<usize> = self.dictionaries.keys()
            .filter(|(lang, _)| *lang == language)
            .map(|(_, len)| *len)
            .collect();
        lengths.sort();
        lengths
    }
}
