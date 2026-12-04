//! Localization System - UILocalize port

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct UILocalize {
    pub key: String,
    pub started: bool,
    pub language: String,
    pub fallback_language: String,
    pub translations: HashMap<String, String>,
}

impl UILocalize {
    pub fn new() -> Self {
        let mut loc = Self::default();
        loc.language = "English".to_string();
        loc.fallback_language = "English".to_string();
        loc
    }

    pub fn start(&mut self) {
        self.started = true;
        self.load_language(self.language.clone());
    }

    pub fn load_language(&mut self, lang: String) {
        self.language = lang;
        self.translations.insert("MENU_NEW_GAME".into(), "New Game".into());
        self.translations.insert("MENU_LOAD_GAME".into(), "Load Game".into());
        self.translations.insert("MENU_OPTIONS".into(), "Options".into());
        self.translations.insert("MENU_EXTRAS".into(), "Extras".into());
        self.translations.insert("MENU_QUIT".into(), "Quit".into());
        self.translations.insert("PAUSE_RESUME".into(), "Resume".into());
        self.translations.insert("PAUSE_QUIT".into(), "Quit to Title".into());
        self.translations.insert("PAUSE_SETTINGS".into(), "Settings".into());
        self.translations.insert("SAVE_GAME".into(), "Save Game".into());
        self.translations.insert("LOAD_GAME".into(), "Load Game".into());
        self.translations.insert("SAVE_OVERWRITE".into(), "Overwrite save?".into());
        self.translations.insert("CONFIRM_DELETE".into(), "Delete this save?".into());
        self.translations.insert("VOLUME_MASTER".into(), "Master Volume".into());
        self.translations.insert("VOLUME_MUSIC".into(), "Music Volume".into());
        self.translations.insert("VOLUME_SFX".into(), "SFX Volume".into());
        self.translations.insert("VOLUME_VOICE".into(), "Voice Volume".into());
        self.translations.insert("GRAPHICS_QUALITY".into(), "Graphics Quality".into());
        self.translations.insert("FULLSCREEN".into(), "Fullscreen".into());
        self.translations.insert("LANGUAGE".into(), "Language".into());
    }

    pub fn get(&self, key: &str) -> String {
        self.translations.get(key).cloned().unwrap_or_else(|| {
            format!("[{}]", key)
        })
    }

    pub fn set_language(&mut self, lang: String) {
        self.load_language(lang);
    }
}