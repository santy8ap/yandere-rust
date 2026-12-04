//! Settings Menu - Graphics, Gameplay, Controls options

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Difficulty {
    Easy, Normal, Hard, MissionMode,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ControlSchemeType {
    KeyboardMouse, Gamepad, Custom,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ColorblindMode {
    None, Protanopia, Deuteranopia, Tritanopia,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum FontSize {
    Small, Medium, Large, ExtraLarge,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct KeyBinding {
    pub action: String,
    pub primary_key: String,
    pub secondary_key: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SettingsScript {
    // Graphics
    pub resolution: (u32, u32),
    pub fullscreen: bool,
    pub vsync: bool,
    pub quality_level: i32,
    pub texture_quality: i32,
    pub shadow_quality: i32,
    pub anti_aliasing: i32,
    pub anisotropic_filtering: i32,
    pub post_processing: bool,
    pub bloom: bool,
    pub motion_blur: bool,
    pub depth_of_field: bool,
    pub ambient_occlusion: bool,

    // Gameplay
    pub difficulty: Difficulty,
    pub auto_save: bool,
    pub tutorial_hints: bool,
    pub blood_enabled: bool,
    pub censorship_mode: bool,

    // Controls
    pub mouse_sensitivity: f32,
    pub invert_mouse: bool,
    pub control_scheme: ControlSchemeType,
    pub key_bindings: Vec<KeyBinding>,

    // Language
    pub language: String,
    pub subtitle_language: String,

    // Accessibility
    pub colorblind_mode: ColorblindMode,
    pub font_size: FontSize,
    pub screen_shake: bool,
    pub camera_shake: bool,
}

impl SettingsScript {
    pub fn new() -> Self {
        Self {
            resolution: (1920, 1080),
            fullscreen: true,
            vsync: true,
            quality_level: 2,
            texture_quality: 2,
            shadow_quality: 2,
            anti_aliasing: 2,
            anisotropic_filtering: 1,
            post_processing: true,
            bloom: true,
            motion_blur: false,
            depth_of_field: true,
            ambient_occlusion: true,
            difficulty: Difficulty::Normal,
            auto_save: true,
            tutorial_hints: true,
            blood_enabled: true,
            censorship_mode: false,
            mouse_sensitivity: 1.0,
            invert_mouse: false,
            control_scheme: ControlSchemeType::KeyboardMouse,
            key_bindings: Vec::new(),
            language: "English".to_string(),
            subtitle_language: "English".to_string(),
            colorblind_mode: ColorblindMode::None,
            font_size: FontSize::Medium,
            screen_shake: true,
            camera_shake: true,
        }
    }

    pub fn apply(&self) {
        // Apply settings to engine
    }

    pub fn reset_to_defaults(&mut self) {
        *self = Self::new();
    }
}
impl Default for SettingsScript {
    fn default() -> Self {
        Self::new()
    }
}
