//! Port of `GameController` / `GameState`: the core game loop, day phases,
//! game-over conditions and the pause / menu flow.
//!
//! The original is a Unity `MonoBehaviour` that drives `Time.timeScale`,
//! shows UI panels and transitions between `GameState` values.  This port
//! keeps the pure state machine and the day-cycle logic; Unity-specific
//! UI and scene management stay in the Bevy layer.

use serde::{Deserialize, Serialize};

use crate::enums::GameOverType;

/// `GameState` from the shipped assembly.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum GameState {
    None = 0,
    /// Title / main menu.
    MainMenu = 1,
    /// The player is in control during the school day.
    Playing = 2,
    /// The day has ended (6:00 PM); results are shown.
    DayOver = 3,
    /// A game-over screen is displayed.
    GameOver = 4,
    /// The game is paused.
    Paused = 5,
}

/// `GameOverType` → whether the run can be continued.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GameOverOutcome {
    /// The player can reload from a save.
    Retry,
    /// The run is permanently ended.
    Permanent,
}

/// The game's top-level state machine.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct GameController {
    pub state: GameState,
    pub day: i32,
    pub week: i32,
    pub game_over_type: GameOverType,
    pub game_over_reason: Option<String>,
    /// True while `T` is held to skip time (the engine speeds the clock up).
    pub time_skipping: bool,
    /// True while the pause menu is open.
    pub paused: bool,
}

impl Default for GameController {
    fn default() -> Self {
        Self {
            state: GameState::MainMenu,
            day: 1,
            week: 1,
            game_over_type: GameOverType::None,
            game_over_reason: None,
            time_skipping: false,
            paused: false,
        }
    }
}

impl GameController {
    pub fn new() -> Self {
        Self::default()
    }

    /// Start a new game day.
    pub fn start_day(&mut self, day: i32) {
        self.day = day;
        self.state = GameState::Playing;
        self.game_over_type = GameOverType::None;
        self.game_over_reason = None;
        self.paused = false;
    }

    /// End the current day (called at 6:00 PM).
    pub fn end_day(&mut self) {
        self.state = GameState::DayOver;
        self.time_skipping = false;
    }

    /// Trigger a game-over.
    pub fn game_over(&mut self, ty: GameOverType, reason: impl Into<String>) {
        self.state = GameState::GameOver;
        self.game_over_type = ty;
        self.game_over_reason = Some(reason.into());
        self.time_skipping = false;
    }

    /// Return to the main menu.
    pub fn return_to_menu(&mut self) {
        self.state = GameState::MainMenu;
        self.game_over_type = GameOverType::None;
        self.game_over_reason = None;
        self.paused = false;
    }

    /// Toggle pause.
    pub fn toggle_pause(&mut self) {
        match self.state {
            GameState::Playing => {
                self.state = GameState::Paused;
                self.paused = true;
            }
            GameState::Paused => {
                self.state = GameState::Playing;
                self.paused = false;
            }
            _ => {}
        }
    }

    /// Whether the game-over is permanent (cannot retry).
    pub fn outcome(&self) -> GameOverOutcome {
        match self.game_over_type {
            GameOverType::Murder | GameOverType::Violence | GameOverType::Weapon => {
                GameOverOutcome::Permanent
            }
            _ => GameOverOutcome::Retry,
        }
    }

    pub fn is_playing(&self) -> bool {
        self.state == GameState::Playing
    }

    pub fn is_paused(&self) -> bool {
        self.state == GameState::Paused
    }

    pub fn is_game_over(&self) -> bool {
        self.state == GameState::GameOver
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn start_day_sets_playing() {
        let mut gc = GameController::new();
        gc.start_day(2);
        assert!(gc.is_playing());
        assert_eq!(gc.day, 2);
        assert_eq!(gc.game_over_type, GameOverType::None);
    }

    #[test]
    fn end_day_leaves_playing() {
        let mut gc = GameController::new();
        gc.start_day(1);
        gc.end_day();
        assert!(!gc.is_playing());
    }

    #[test]
    fn game_over_turns_off_time_skip() {
        let mut gc = GameController::new();
        gc.start_day(1);
        gc.time_skipping = true;
        gc.game_over(GameOverType::Murder, "test".to_owned());
        assert!(!gc.time_skipping);
        assert!(gc.is_game_over());
        assert_eq!(gc.outcome(), GameOverOutcome::Permanent);
    }

    #[test]
    fn toggle_pause() {
        let mut gc = GameController::new();
        gc.start_day(1);
        gc.toggle_pause();
        assert!(gc.is_paused());
        gc.toggle_pause();
        assert!(gc.is_playing());
    }
}
