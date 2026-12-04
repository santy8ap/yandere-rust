//! Title Menu - Main title screen with skyboxes, animations, and transitions

use serde::{Deserialize, Serialize};
use crate::yandere_script::YandereScript;

/// Title Menu - Main title screen
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct TitleMenuScript {
    // Skyboxes and materials (handles)
    pub cute_skybox: Option<u64>,
    pub dark_skybox: Option<u64>,
    pub starry_night_skybox: Option<u64>,
    pub sunny2_skybox: Option<u64>,

    // UI Elements
    pub highlight: Option<u64>,
    pub spine: Vec<u64>,
    pub arm: Vec<u64>,
    pub darkness: Option<u64>,

    // Positioning
    pub perma_position_l: (f32, f32, f32),
    pub perma_position_r: (f32, f32, f32),

    // State
    pub never_change: bool,
    pub love_sick: bool,
    pub fade_out: bool,
    pub turning: bool,
    pub fading: bool,
    pub selection_count: i32,
    pub selected: i32,
    pub input_timer: f32,
    pub fade_speed: f32,
    pub late_timer: f32,
    pub rotation_y: f32,
    pub rotation_z: f32,
    pub volume: f32,
    pub timer: f32,
    pub phase: i32,

    // References
    pub yandere_id: Option<usize>,
    pub student_manager_id: Option<usize>,
}

impl TitleMenuScript {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn start(&mut self) {
        self.phase = 0;
        self.selected = 0;
        self.selection_count = 4; // New Game, Load Game, Options, Extras
        self.volume = 1.0;
        self.fade_speed = 1.0;
        self.never_change = false;
        self.love_sick = false;
    }

    pub fn update(&mut self, dt: f32, _yandere: &mut crate::yandere_script::YandereScript) {
        self.timer += dt;

        match self.phase {
            0 => { // Fade in
                self.fading = true;
                if self.timer > 2.0 {
                    self.phase = 1;
                    self.timer = 0.0;
                    self.fading = false;
                }
            }
            1 => { // Main menu
                if self.input_timer > 0.0 {
                    self.input_timer -= dt;
                }
            }
            2 => { // Transition to game
                self.fade_out = true;
                if self.timer > 1.0 {
                    self.phase = 3;
                }
            }
            _ => {}
        }

        // Rotation animation
        self.rotation_y = (self.rotation_y + dt * 10.0) % 360.0;
    }

    pub fn select_next(&mut self) {
        if self.input_timer <= 0.0 {
            self.selected = (self.selected + 1) % self.selection_count;
            self.input_timer = 0.2;
        }
    }

    pub fn select_previous(&mut self) {
        if self.input_timer <= 0.0 {
            self.selected = (self.selected - 1 + self.selection_count) % self.selection_count;
            self.input_timer = 0.2;
        }
    }

    pub fn confirm_selection(&mut self) -> super::MenuState {
        match self.selected {
            0 => super::MenuState::Main,
            1 => super::MenuState::SaveLoad,
            2 => super::MenuState::Settings,
            3 => super::MenuState::Extras,
            _ => super::MenuState::Title,
        }
    }
}