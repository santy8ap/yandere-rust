//! Weapon Menu - Weapon selection and management

use serde::{Deserialize, Serialize};
use crate::yandere_script::YandereScript;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct WeaponSlot {
    pub name: String,
    pub weapon_type: String,
    pub damage: f32,
    pub range: f32,
    pub durability: f32,
    pub max_durability: f32,
    pub is_bloody: bool,
    pub is_concealed: bool,
    pub icon: Option<u64>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct WeaponMenuScript {
    pub student_manager_id: Option<usize>,
    pub input_device_id: Option<usize>,
    pub pause_screen_id: Option<usize>,
    pub yandere_id: Option<usize>,
    pub input_manager_id: Option<usize>,

    pub keyboard_panel: Option<u64>,
    pub panel: Option<u64>,
    pub keyboard_menu: Option<u64>,
    pub keyboard_bg: Vec<u64>,
    pub keyboard_outline: Vec<u64>,
    pub keyboard_item: Vec<u64>,
    pub equip_case_weapon_button: Option<u64>,
    pub equip_case_weapon_key: Option<u64>,

    pub bg: Vec<u64>,
    pub outline: Vec<u64>,
    pub item: Vec<u64>,

    pub selected: i32,
    pub original_color: (f32, f32, f32, f32),
    pub button: Option<u64>,
    pub timer: f32,
    pub audio_source: Option<u64>,
    pub change_sfx: Option<u64>,
    pub close_sfx: Option<u64>,

    pub keyboard_show: bool,
    pub released: bool,
    pub showing: bool,
    pub show: bool,

    pub weapons: Vec<WeaponSlot>,
    pub selected_weapon: usize,
}

impl WeaponMenuScript {
    pub fn new() -> Self {
        Self {
            weapons: Vec::new(),
            selected_weapon: 0,
            original_color: (1.0, 1.0, 1.0, 1.0),
            timer: 0.0,
            ..Default::default()
        }
    }

    pub fn add_weapon(&mut self, weapon: WeaponSlot) {
        self.weapons.push(weapon);
    }

    pub fn select_weapon(&mut self, index: usize) {
        if index < self.weapons.len() {
            self.selected_weapon = index;
            self.timer = 0.0;
        }
    }

    pub fn get_selected_weapon(&self) -> Option<&WeaponSlot> {
        self.weapons.get(self.selected_weapon)
    }
}