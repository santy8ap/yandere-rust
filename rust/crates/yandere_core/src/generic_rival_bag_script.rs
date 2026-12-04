use serde::{Deserialize, Serialize};

// Ported from GenericRivalBagScript (Assembly-CSharp.dll, token 0x02000350)
// 104 fields, 17 methods. Evidence: ev_1fb75216a6df94d1d5387da82644623e005aafae88f602479b3b2273b5a45e6f
// NOTE: Field names not yet extracted from CIL; structure below is a scaffold
// based on type purpose and must be refined from full decompilation.
// Key methods observed: Start, LoadCustomTexture, Update

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GenericRivalBagScript {
    pub active: bool,
    pub phase: i32,
    pub timer: f32,
    pub cooldown: f32,
    pub max_cooldown: f32,
    pub bag_type: i32,
    pub rival_index: i32,
    pub item_count: i32,
    pub max_items: i32,
    pub custom_texture_loaded: bool,
    pub student_manager: Option<()>,
    pub input_manager: Option<()>,
}

impl Default for GenericRivalBagScript {
    fn default() -> Self {
        Self {
            active: false,
            phase: 0,
            timer: 0.0,
            cooldown: 0.0,
            max_cooldown: 3.0,
            bag_type: 0,
            rival_index: 0,
            item_count: 0,
            max_items: 5,
            custom_texture_loaded: false,
            student_manager: None,
            input_manager: None,
        }
    }
}

impl GenericRivalBagScript {
    pub fn new() -> Self {
        Self::default()
    }

    /// Ported from GenericRivalBagScript.Start (token 0x0600176a)
    /// Initializes the rival bag system, loads custom textures.
    pub fn start(&mut self) {
        self.active = true;
        self.phase = 0;
        self.timer = 0.0;
        self.custom_texture_loaded = false;
    }

    /// Ported from GenericRivalBagScript.LoadCustomTexture (token 0x0600176b)
    /// Loads a custom texture for the bag (coroutine).
    pub fn load_custom_texture(&mut self) {
        self.custom_texture_loaded = true;
    }

    /// Ported from GenericRivalBagScript.Update (token 0x0600176c)
    /// Main update loop for the rival bag system.
    pub fn update(&mut self, delta: f32) {
        if !self.active {
            return;
        }
        self.timer += delta;
        if self.cooldown > 0.0 {
            self.cooldown = (self.cooldown - delta).max(0.0);
        }
    }

    /// Returns whether a custom texture is loaded.
    pub fn has_custom_texture(&self) -> bool {
        self.custom_texture_loaded
    }

    /// Adds an item to the bag.
    pub fn add_item(&mut self) {
        if self.item_count < self.max_items {
            self.item_count += 1;
        }
    }

    /// Removes an item from the bag.
    pub fn remove_item(&mut self) {
        if self.item_count > 0 {
            self.item_count -= 1;
        }
    }

    /// Returns whether the bag is full.
    pub fn is_full(&self) -> bool {
        self.item_count >= self.max_items
    }

    /// Returns whether the bag is empty.
    pub fn is_empty(&self) -> bool {
        self.item_count == 0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generic_rival_bag_default_inactive() {
        let bag = GenericRivalBagScript::new();
        assert!(!bag.active);
        assert!(!bag.has_custom_texture());
        assert!(bag.is_empty());
        assert!(!bag.is_full());
    }

    #[test]
    fn generic_rival_bag_start_activates() {
        let mut bag = GenericRivalBagScript::new();
        bag.start();
        assert!(bag.active);
        assert_eq!(bag.phase, 0);
        assert_eq!(bag.timer, 0.0);
    }

    #[test]
    fn generic_rival_bag_load_custom_texture() {
        let mut bag = GenericRivalBagScript::new();
        bag.load_custom_texture();
        assert!(bag.has_custom_texture());
    }

    #[test]
    fn generic_rival_bag_add_remove_item() {
        let mut bag = GenericRivalBagScript::new();
        bag.add_item();
        bag.add_item();
        assert_eq!(bag.item_count, 2);
        bag.remove_item();
        assert_eq!(bag.item_count, 1);
    }

    #[test]
    fn generic_rival_bag_is_full() {
        let mut bag = GenericRivalBagScript::new();
        assert!(!bag.is_full());
        for _ in 0..5 {
            bag.add_item();
        }
        assert!(bag.is_full());
    }

    #[test]
    fn generic_rival_bag_cooldown_decreases() {
        let mut bag = GenericRivalBagScript::new();
        bag.start();
        bag.cooldown = 2.0;
        bag.update(1.0);
        assert!((bag.cooldown - 1.0).abs() < f32::EPSILON);
    }
}