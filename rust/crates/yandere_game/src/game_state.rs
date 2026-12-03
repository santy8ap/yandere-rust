//! Integration of `yandere_core::game_state::GameController` with Bevy.
//!
//! Drives the top-level game loop: menu → playing → day-over → game-over,
//! with pause toggle and time-skip.

use bevy::prelude::*;

use yandere_core::enums::GameOverType;
use yandere_core::game_state::{GameController, GameState};

#[derive(Resource, Default)]
pub struct YandereGameState(pub GameController);

pub struct GameStatePlugin;

impl Plugin for GameStatePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<YandereGameState>()
            .add_systems(Startup, start_new_day)
            .add_systems(Update, (handle_input, handle_time_skip).chain());
    }
}

fn start_new_day(mut game: ResMut<YandereGameState>) {
    game.0.start_day(1);
}

fn handle_input(keys: Res<ButtonInput<KeyCode>>, mut game: ResMut<YandereGameState>) {
    if keys.just_pressed(KeyCode::Escape) {
        game.0.toggle_pause();
    }

    if game.0.is_game_over() && keys.just_pressed(KeyCode::KeyR) {
        let day = game.0.day;
        match game.0.outcome() {
            yandere_core::game_state::GameOverOutcome::Retry => {
                game.0.start_day(day);
            }
            yandere_core::game_state::GameOverOutcome::Permanent => {
                game.0.return_to_menu();
            }
        }
    }
}

fn handle_time_skip(keys: Res<ButtonInput<KeyCode>>, mut game: ResMut<YandereGameState>) {
    let skipping = keys.pressed(KeyCode::KeyT) && game.0.is_playing();
    game.0.time_skipping = skipping;
}

impl YandereGameState {
    pub fn trigger_game_over(&mut self, ty: GameOverType, reason: impl Into<String>) {
        self.0.game_over(ty, reason);
    }

    pub fn state(&self) -> GameState {
        self.0.state
    }

    pub fn is_playing(&self) -> bool {
        self.0.is_playing()
    }

    pub fn is_paused(&self) -> bool {
        self.0.is_paused()
    }

    pub fn is_game_over(&self) -> bool {
        self.0.is_game_over()
    }
}
