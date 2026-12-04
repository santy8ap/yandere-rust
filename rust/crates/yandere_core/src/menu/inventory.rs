//! Inventory Menu - Item management

use serde::{Deserialize, Serialize};
use crate::yandere_script::YandereScript;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum InventoryCategory {
    All, Weapons, Clothing, Items, Evidence, Gifts, Notes,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct InventorySlot {
    pub item_name: String,
    pub item_type: String,
    pub quantity: i32,
    pub icon: Option<u64>,
    pub is_equipped: bool,
    pub is_favorite: bool,
    pub description: String,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct InventoryMenuScript {
    pub slots: Vec<InventorySlot>,
    pub selected_slot: usize,
    pub category: InventoryCategory,
    pub is_open: bool,
    pub yandere_id: Option<usize>,
    pub prompt_bar_id: Option<usize>,
    pub description_panel: Option<u64>,
    pub item_icon: Option<u64>,
    pub item_name_label: Option<u64>,
    pub item_description_label: Option<u64>,
}

impl InventoryMenuScript {
    pub fn new() -> Self {
        Self {
            slots: Vec::with_capacity(20),
            category: InventoryCategory::All,
            ..Default::default()
        }
    }

    pub fn add_item(&mut self, item: InventorySlot) {
        if self.slots.len() < 20 {
            self.slots.push(item);
        }
    }

    pub fn remove_item(&mut self, index: usize) -> Option<InventorySlot> {
        if index < self.slots.len() {
            Some(self.slots.remove(index))
        } else { None }
    }

    pub fn get_filtered_slots(&self) -> Vec<&InventorySlot> {
        self.slots.iter()
            .filter(|s| matches!(self.category, InventoryCategory::All) || s.item_type == format!("{:?}", self.category))
            .collect()
    }
}
impl Default for InventoryCategory {
    fn default() -> Self {
        Self::All
    }
}
