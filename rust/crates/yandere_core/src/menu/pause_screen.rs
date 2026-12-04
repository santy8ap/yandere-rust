//! Pause Screen - In-game pause menu with multiple sub-menus

use serde::{Deserialize, Serialize};
use crate::yandere_script::YandereScript;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum PauseSubMenu {
    Main,
    StudentInfo,
    Inventory,
    Weapon,
    PassTime,
    Schedule,
    TaskList,
    Schemes,
    QuitConfirmation,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct PauseScreenScript {
    // Sub-menu references
    pub student_info_id: Option<usize>,
    pub inventory_id: Option<usize>,
    pub weapon_id: Option<usize>,
    pub pass_time_id: Option<usize>,
    pub schedule_id: Option<usize>,
    pub task_list_id: Option<usize>,
    pub schemes_id: Option<usize>,
    pub yandere_id: Option<usize>,
    pub rpg_camera_id: Option<usize>,
    pub police_id: Option<usize>,
    pub clock_id: Option<usize>,
    pub stats_id: Option<usize>,
    pub hint_id: Option<usize>,
    pub map_id: Option<usize>,

    // Labels
    pub selection_label: Option<u64>,
    pub quit_label: Option<u64>,
    pub yes_label: Option<u64>,

    // Panels
    pub panel: Option<u64>,
    pub wifi: Option<u64>,
    pub new_mission_mode_window: Option<u64>,
    pub mission_mode_label: Option<u64>,
    pub mission_mode_icons: Option<u64>,
    pub schemes_sub_menu: Option<u64>,

    // State
    pub is_open: bool,
    pub current_submenu: PauseSubMenu,
    pub selection: i32,
    pub mission_mode: bool,
}

impl PauseScreenScript {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn open(&mut self) {
        self.is_open = true;
        self.current_submenu = PauseSubMenu::Main;
        self.selection = 0;
    }

    pub fn close(&mut self) {
        self.is_open = false;
        self.current_submenu = PauseSubMenu::Main;
    }

    pub fn update(&mut self, dt: f32, _yandere: &mut crate::yandere_script::YandereScript) {
        if !self.is_open { return; }
    }
}
impl Default for PauseSubMenu {
    fn default() -> Self {
        Self::Main
    }
}
