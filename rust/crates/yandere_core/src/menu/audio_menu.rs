//! Audio Menu - Music, SFX, Voice volume controls

use serde::{Deserialize, Serialize};
use crate::yandere_script::YandereScript;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum VolumeCategory {
    Master, Music, SFX, Voice, Subtitles,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct AudioMenuScript {
    pub input_manager_id: Option<usize>,
    pub pause_screen_id: Option<usize>,
    pub prompt_bar_id: Option<usize>,
    pub jukebox_id: Option<usize>,

    pub current_track_label: Option<u64>,
    pub music_volume_label: Option<u64>,
    pub subtitles_on_off_label: Option<u64>,
    pub volume_message: Option<u64>,

    pub subtitle_panel: Option<u64>,
    pub selection_limit: i32,
    pub selected: i32,
    pub highlight: Option<u64>,

    pub custom_music_menu: Option<u64>,

    // Volumes
    pub abc_volume: f32,      // Master
    pub music_volume: f32,
    pub sfx_volume: f32,
    pub voice_volume: f32,
    pub subtitle_volume: f32,

    pub subtitles_enabled: bool,
    pub custom_music_enabled: bool,
}

impl AudioMenuScript {
    pub fn new() -> Self {
        Self {
            selection_limit: 6,
            selected: 0,
            abc_volume: 1.0,
            music_volume: 1.0,
            sfx_volume: 1.0,
            voice_volume: 1.0,
            subtitle_volume: 1.0,
            subtitles_enabled: true,
            custom_music_enabled: false,
            ..Default::default()
        }
    }

    pub fn update_volume(&mut self, category: VolumeCategory, value: f32) {
        match category {
            VolumeCategory::Master => self.abc_volume = value.clamp(0.0, 1.0),
            VolumeCategory::Music => self.music_volume = value.clamp(0.0, 1.0),
            VolumeCategory::SFX => self.sfx_volume = value.clamp(0.0, 1.0),
            VolumeCategory::Voice => self.voice_volume = value.clamp(0.0, 1.0),
            VolumeCategory::Subtitles => self.subtitle_volume = value.clamp(0.0, 1.0),
        }
    }
}