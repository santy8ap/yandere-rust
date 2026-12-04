use serde::{Deserialize, Serialize};

// Ported from SettingsScript (Assembly-CSharp.dll, token 0x020004e1)
// 28 fields, 5 methods. Evidence: ev_ed3e59f088d9d61836680287a2fa586b8879c3da98a6d7a670cecd2591fbfa33
// Settings management: game settings, audio, graphics, controls.

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SettingsScript {
    pub active: bool,
    pub student_manager: Option<crate::student_manager_script::StudentManagerScript>,
    pub audio_volume: f32,
    pub music_volume: f32,
    pub voice_volume: f32,
    pub sfx_volume: f32,
    pub graphics_quality: i32,
    pub resolution_width: i32,
    pub resolution_height: i32,
    pub fullscreen: bool,
    pub v_sync: bool,
    pub anti_aliasing: i32,
    pub shadows: bool,
    pub texture_quality: i32,
    pub effect_quality: i32,
    pub language: i32,
    pub keyboard_layout: i32,
    pub controller_enabled: bool,
    pub auto_save: bool,
    pub tutorial_hints: bool,
    pub blood_effects: bool,
    pub ragdoll_effects: bool,
    pub lens_flare: bool,
    pub motion_blur: bool,
    pub depth_of_field: bool,
    pub bloom: bool,
}

impl Default for SettingsScript {
    fn default() -> Self {
        Self {
            active: false,
            student_manager: None,
            audio_volume: 1.0,
            music_volume: 0.7,
            voice_volume: 1.0,
            sfx_volume: 0.8,
            graphics_quality: 2,
            resolution_width: 1920,
            resolution_height: 1080,
            fullscreen: false,
            v_sync: true,
            anti_aliasing: 2,
            shadows: true,
            texture_quality: 2,
            effect_quality: 2,
            language: 0,
            keyboard_layout: 0,
            controller_enabled: false,
            auto_save: true,
            tutorial_hints: true,
            blood_effects: true,
            ragdoll_effects: true,
            lens_flare: false,
            motion_blur: false,
            depth_of_field: false,
            bloom: true,
        }
    }
}

impl SettingsScript {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn open_settings(&mut self) {
        self.active = true;
    }

    pub fn close_settings(&mut self) {
        self.active = false;
    }

    pub fn set_audio_volume(&mut self, volume: f32) {
        self.audio_volume = volume.clamp(0.0, 1.0);
    }

    pub fn set_music_volume(&mut self, volume: f32) {
        self.music_volume = volume.clamp(0.0, 1.0);
    }

    pub fn set_graphics_quality(&mut self, quality: i32) {
        self.graphics_quality = quality.clamp(0, 3);
    }

    pub fn toggle_fullscreen(&mut self) {
        self.fullscreen = !self.fullscreen;
    }

    pub fn toggle_vsync(&mut self) {
        self.v_sync = !self.v_sync;
    }

    pub fn is_active(&self) -> bool {
        self.active
    }

    pub fn get_audio_volume(&self) -> f32 {
        self.audio_volume
    }

    pub fn get_graphics_quality(&self) -> i32 {
        self.graphics_quality
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settings_default_inactive() {
        let settings = SettingsScript::new();
        assert!(!settings.active);
        assert_eq!(settings.audio_volume, 1.0);
        assert_eq!(settings.graphics_quality, 2);
    }

    #[test]
    fn settings_open_close() {
        let mut settings = SettingsScript::new();
        settings.open_settings();
        assert!(settings.active);
        settings.close_settings();
        assert!(!settings.active);
    }

    #[test]
    fn settings_set_audio_volume() {
        let mut settings = SettingsScript::new();
        settings.set_audio_volume(0.5);
        assert_eq!(settings.get_audio_volume(), 0.5);
    }

    #[test]
    fn settings_set_graphics_quality() {
        let mut settings = SettingsScript::new();
        settings.set_graphics_quality(3);
        assert_eq!(settings.get_graphics_quality(), 3);
    }

    #[test]
    fn settings_toggle_fullscreen() {
        let mut settings = SettingsScript::new();
        assert!(!settings.fullscreen);
        settings.toggle_fullscreen();
        assert!(settings.fullscreen);
        settings.toggle_fullscreen();
        assert!(!settings.fullscreen);
    }
}