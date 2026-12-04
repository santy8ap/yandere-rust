//! Menu Manager - Coordinates all menus

use serde::{Deserialize, Serialize};
use crate::yandere_script::YandereScript;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum MenuState {
    Title,
    Main,
    Pause,
    Inventory,
    Weapon,
    StudentInfo,
    Audio,
    Settings,
    Schemes,
    SaveLoad,
    MissionMode,
    Extras,
    Credits,
    None,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct MenuManager {
    pub title_menu: super::title_menu::TitleMenuScript,
    pub pause_screen: super::pause_screen::PauseScreenScript,
    pub save_load_menu: super::save_load::SaveLoadMenuScript,
    pub audio_menu: super::audio_menu::AudioMenuScript,
    pub settings: super::settings::SettingsScript,
    pub scheme_manager: super::scheme_manager::SchemeManagerScript,
    pub inventory_menu: super::inventory::InventoryMenuScript,
    pub weapon_menu: super::weapon_menu::WeaponMenuScript,
    pub student_info_menu: super::student_info::StudentInfoMenuScript,
    pub hud: super::hud2::HUD,
    pub localize: super::localization::UILocalize,

    pub current_menu: MenuState,
    pub previous_menu: MenuState,
    pub menu_stack: Vec<MenuState>,
}

impl MenuManager {
    pub fn new() -> Self {
        let mut mgr = Self::default();
        mgr.localize.start();
        mgr.scheme_manager = super::scheme_manager::SchemeManagerScript::new();
        mgr
    }

    pub fn open_menu(&mut self, state: MenuState) {
        self.previous_menu = self.current_menu;
        if self.current_menu != MenuState::None {
            self.menu_stack.push(self.current_menu);
        }
        self.current_menu = state;
    }

    pub fn close_menu(&mut self) {
        if let Some(prev) = self.menu_stack.pop() {
            self.previous_menu = self.current_menu;
            self.current_menu = prev;
        } else {
            self.current_menu = MenuState::None;
        }
    }

    pub fn update(&mut self, dt: f32, yandere: &mut YandereScript) {
        self.hud.update(dt, yandere);

        match self.current_menu {
            MenuState::Title => self.title_menu.update(dt, yandere),
            MenuState::Pause => self.pause_screen.update(dt, yandere),
            _ => {}
        }
    }

    pub fn get_text(&self, key: &str) -> String {
        self.localize.get(key)
    }
}
impl Default for MenuState {
    fn default() -> Self {
        Self::None
    }
}
