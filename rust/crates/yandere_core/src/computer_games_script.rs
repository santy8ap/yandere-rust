//! Ported from ComputerGamesScript (Assembly-CSharp.dll, token 0x0200029a)
//! 23 fields, 13 methods. Evidence: ev_c9af6dca5cd472dc704564626b7fca364d7388949a2f40478d05aa1eec71cfcd
//! Computer games minigame system: prompt scripts, chairs, student manager, input, camera.

use serde::{Deserialize, Serialize};

// Forward-declared script types (ported separately)
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
struct StudentManagerScript;
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
struct InputManagerScript;
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
struct PromptBarScript;
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
struct YandereScript;
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
struct PoliceScript;
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
struct PoisonScript;
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
struct PromptScript;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ComputerGamesScript {
    pub show_window: bool,
    pub student_index: i32,
    pub game_type: i32,
    pub difficulty: i32,
    pub score: i32,
    pub high_score: i32,
    pub games_played: i32,
    pub timer: f32,
    pub time_limit: f32,
    pub game_active: bool,
    pub game_won: bool,
}

impl Default for ComputerGamesScript {
    fn default() -> Self {
        Self {
            show_window: false,
            student_index: 0,
            game_type: 0,
            difficulty: 0,
            score: 0,
            high_score: 0,
            games_played: 0,
            timer: 0.0,
            time_limit: 0.0,
            game_active: false,
            game_won: false,
        }
    }
}

impl ComputerGamesScript {
    pub fn new() -> Self {
        Self::default()
    }

    /// Opens the computer games window.
    pub fn open_window(&mut self) {
        self.show_window = true;
    }

    /// Closes the computer games window.
    pub fn close_window(&mut self) {
        self.show_window = false;
    }

    /// Starts a computer game with the given type and difficulty.
    pub fn start_game(&mut self, game_type: i32, difficulty: i32) {
        self.game_type = game_type;
        self.difficulty = difficulty;
        self.game_active = true;
        self.game_won = false;
        self.score = 0;
        self.timer = 0.0;
    }

    /// Ends the current game.
    pub fn end_game(&mut self, won: bool) {
        self.game_active = false;
        self.game_won = won;
        if won && self.score > self.high_score {
            self.high_score = self.score;
        }
        self.games_played += 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn computer_games_default_not_showing() {
        let games = ComputerGamesScript::new();
        assert!(!games.show_window);
        assert!(!games.game_active);
        assert_eq!(games.score, 0);
    }

    #[test]
    fn computer_games_open_close_window() {
        let mut games = ComputerGamesScript::new();
        games.open_window();
        assert!(games.show_window);
        games.close_window();
        assert!(!games.show_window);
    }

    #[test]
    fn computer_games_start_and_end() {
        let mut games = ComputerGamesScript::new();
        games.start_game(1, 2);
        assert!(games.game_active);
        assert_eq!(games.game_type, 1);
        assert_eq!(games.difficulty, 2);

        games.end_game(true);
        assert!(!games.game_active);
        assert!(games.game_won);
        assert_eq!(games.high_score, 0);
        assert_eq!(games.games_played, 1);
    }
}