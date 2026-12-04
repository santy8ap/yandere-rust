//! Save/Load Menu - Handle save file operations

use serde::{Deserialize, Serialize};
use crate::yandere_script::YandereScript;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SaveSlot {
    pub slot_id: usize,
    pub profile: i32,
    pub date: String,
    pub time: String,
    pub day: i32,
    pub reputation: f32,
    pub money: f32,
    pub sanity: f32,
    pub thumbnail: Option<u64>,
    pub is_empty: bool,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct SaveLoadMenuScript {
    pub save_slots: Vec<SaveSlot>,
    pub current_slot: usize,
    pub is_saving: bool,
    pub is_loading: bool,
    pub confirmation_open: bool,
    pub selected_file: Option<String>,
}

impl SaveLoadMenuScript {
    pub fn new() -> Self {
        let mut menu = Self::default();
        menu.save_slots = (0..10).map(|i| SaveSlot {
            slot_id: i,
            profile: 0,
            date: String::new(),
            time: String::new(),
            day: 0,
            reputation: 0.0,
            money: 0.0,
            sanity: 100.0,
            thumbnail: None,
            is_empty: true,
        }).collect();
        menu
    }

    pub fn save_game(&mut self, slot: usize, yandere: &YandereScript) {
        if slot < self.save_slots.len() {
            self.save_slots[slot] = SaveSlot {
                slot_id: slot,
                profile: 0,
                date: format!("Week {}", 1),
                time: "8:00".to_string(),
                day: 1,
                reputation: yandere.reputation.value(),
                money: yandere.money,
                sanity: yandere.sanity,
                thumbnail: None,
                is_empty: false,
            };
        }
    }

    pub fn load_game(&self, slot: usize) -> Option<&SaveSlot> {
        if slot < self.save_slots.len() && !self.save_slots[slot].is_empty {
            Some(&self.save_slots[slot])
        } else {
            None
        }
    }
}