//! Port of `PickUpScript` — the item pickup/drop system.
//!
//! The original handles picking up, dropping, equipping, and managing items
//! including weapons, evidence, and special objects. It tracks rigidbody
//! constraints, blood cleaning, incineration, and item state.

use serde::{Deserialize, Serialize};

use crate::enums::{BucketContentsType, SpawnedObjectType};
use crate::yandere_script::YandereScript;

/// PickUpScript — manages item pickups, drops, and interactions.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct PickUpScript {
    // ===== Physics/Rigidbody =====
    pub original_constraints: u32,
    // pub folded_uniform: Option<FoldedUniformScript>,  // TODO: implement when available
    // pub blood_cleaner: Option<BloodCleanerScript>,  // TODO: implement when available
    // pub incinerator: Option<IncineratorScript>,     // TODO: implement when available

    // ===== Item State =====
    pub picked_up: bool,
    pub dropped: bool,
    pub in_yandere_hands: bool,
    pub in_inventory: bool,
    pub concealed: bool,
    pub evidence: bool,
    pub murder_weapon: bool,
    pub suspicious: bool,
    pub undroppable: bool,
    pub weapon_effect: bool,
    pub can_be_picked_up: bool,
    pub can_be_dropped: bool,
    pub can_be_concealed: bool,
    pub can_be_incinerated: bool,
    pub can_be_cleaned: bool,

    // ===== Item Identity =====
    pub item_type: SpawnedObjectType,
    pub bucket_contents: BucketContentsType,
    pub item_name: String,
    pub item_id: i32,

    // ===== Blood/Cleaning =====
    pub bloody: bool,
    pub blood_amount: f32,
    pub clean_progress: f32,

    // ===== Physics =====
    pub rigidbody_constraints: u32,
    pub is_kinematic: bool,
    pub use_gravity: bool,
    pub collider_enabled: bool,

    // ===== Visual =====
    pub renderer_enabled: bool,
    pub outline_enabled: bool,
    pub prompt_active: bool,

    // ===== Timers =====
    pub pickup_cooldown: f32,
    pub drop_cooldown: f32,
    pub blood_clean_timer: f32,
    pub incinerate_timer: f32,

    // ===== References =====
    pub yandere: Option<usize>,
    pub student_manager: Option<usize>,
    pub police: Option<usize>,
    pub prompt_parent: Option<usize>,
    pub blood_particles: Option<usize>,
    pub clean_effect: Option<usize>,
    pub incinerate_effect: Option<usize>,
}

impl PickUpScript {
    pub fn new() -> Self {
        Self::default()
    }

    // ===== Pickup/Drop =====

    /// Attempt to pick up this item.
    pub fn pick_up(&mut self, yandere: &mut YandereScript) -> bool {
        if !self.can_be_picked_up || self.picked_up {
            return false;
        }

        if yandere.inventory.len() >= yandere.max_inventory_slots {
            return false;
        }

        self.picked_up = true;
        self.in_yandere_hands = true;
        self.in_inventory = true;
        self.dropped = false;
        yandere.inventory.push(self.item_name.clone());
        yandere.current_item = Some(self.item_name.clone());

        self.update_rigidbody_for_pickup();
        true
    }

    /// Drop the item from hands.
    pub fn drop(&mut self, yandere: &mut YandereScript) -> bool {
        if !self.in_yandere_hands {
            return false;
        }

        self.in_yandere_hands = false;
        self.dropped = true;
        self.picked_up = false;
        yandere.current_item = None;

        self.update_rigidbody_for_drop();
        true
    }

    /// Equip as weapon.
    pub fn equip(&mut self, yandere: &mut YandereScript) -> bool {
        if !self.in_inventory {
            return false;
        }

        yandere.equipped_weapon = Some(self.item_name.clone());
        yandere.current_item = Some(self.item_name.clone());
        self.concealed = false;
        true
    }

    /// Unequip weapon.
    pub fn unequip(&mut self, yandere: &mut YandereScript) {
        if yandere.equipped_weapon.as_ref() == Some(&self.item_name) {
            yandere.equipped_weapon = None;
        }
        if yandere.current_item.as_ref() == Some(&self.item_name) {
            yandere.current_item = None;
        }
        self.concealed = false;
    }

    /// Toggle concealment.
    pub fn toggle_conceal(&mut self) {
        self.concealed = !self.concealed;
    }

    // ===== Blood/Cleaning =====

    /// Add blood to the item.
    pub fn add_blood(&mut self, amount: f32) {
        self.bloody = true;
        self.blood_amount = (self.blood_amount + amount).min(100.0);
        self.evidence = true;
    }

    /// Clean blood from the item.
    pub fn clean_blood(&mut self, dt: f32, cleaning_power: f32) -> bool {
        if !self.bloody {
            return true;
        }

        self.clean_progress += dt * cleaning_power;
        if self.clean_progress >= 100.0 {
            self.bloody = false;
            self.blood_amount = 0.0;
            self.evidence = false;
            self.clean_progress = 0.0;
            return true;
        }
        false
    }

    // ===== Incineration =====

    /// Start incineration process.
    pub fn start_incineration(&mut self) -> bool {
        if !self.can_be_incinerated {
            return false;
        }
        self.incinerate_timer = 5.0;
        true
    }

    /// Update incineration.
    pub fn update_incineration(&mut self, dt: f32) -> bool {
        if self.incinerate_timer <= 0.0 {
            return false;
        }

        self.incinerate_timer -= dt;
        if self.incinerate_timer <= 0.0 {
            return true;
        }
        false
    }

    // ===== Evidence =====

    /// Mark as murder weapon.
    pub fn mark_murder_weapon(&mut self) {
        self.murder_weapon = true;
        self.evidence = true;
        self.suspicious = true;
    }

    /// Mark as suspicious.
    pub fn mark_suspicious(&mut self) {
        self.suspicious = true;
    }

    /// Clear evidence status.
    pub fn clear_evidence(&mut self) {
        self.evidence = false;
        self.murder_weapon = false;
        self.suspicious = false;
    }

    // ===== Rigidbody =====

    fn update_rigidbody_for_pickup(&mut self) {
        self.is_kinematic = true;
        self.use_gravity = false;
        self.collider_enabled = false;
        self.rigidbody_constraints = 0xFFFFFFFF;
    }

    fn update_rigidbody_for_drop(&mut self) {
        self.is_kinematic = false;
        self.use_gravity = true;
        self.collider_enabled = true;
        self.rigidbody_constraints = self.original_constraints;
    }

    /// Save original rigidbody constraints.
    pub fn save_constraints(&mut self, constraints: u32) {
        self.original_constraints = constraints;
    }

    // ===== Cooldowns =====

    pub fn can_pick_up(&self) -> bool {
        self.can_be_picked_up && self.pickup_cooldown <= 0.0
    }

    pub fn can_drop(&self) -> bool {
        self.can_be_dropped && self.drop_cooldown <= 0.0
    }

    pub fn update_cooldowns(&mut self, dt: f32) {
        self.pickup_cooldown = (self.pickup_cooldown - dt).max(0.0);
        self.drop_cooldown = (self.drop_cooldown - dt).max(0.0);
    }

    // ===== Visual/Prompt =====

    pub fn show_prompt(&mut self, show: bool) {
        self.prompt_active = show;
    }

    pub fn set_outline(&mut self, enabled: bool) {
        self.outline_enabled = enabled;
    }

    // ===== Update =====

    pub fn update(&mut self, dt: f32, yandere: &mut Option<YandereScript>) {
        self.update_cooldowns(dt);

        if self.bloody {
            self.blood_clean_timer += dt;
        }

        if let Some(y) = yandere {
            self.in_yandere_hands = y.current_item.as_ref() == Some(&self.item_name);
            self.in_inventory = y.inventory.contains(&self.item_name);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::enums::SpawnedObjectType;
    use crate::yandere_script::YandereScript;

    #[test]
    fn pickup_adds_to_inventory() {
        let mut item = PickUpScript {
            item_name: "Knife".to_string(),
            item_type: SpawnedObjectType::None,
            can_be_picked_up: true,
            ..Default::default()
        };
        let mut yandere = YandereScript::new();

        assert!(item.pick_up(&mut yandere));
        assert!(item.in_yandere_hands);
        assert!(item.in_inventory);
        assert_eq!(yandere.inventory.len(), 1);
        assert_eq!(yandere.current_item, Some("Knife".to_string()));
    }

    #[test]
    fn drop_removes_from_hands() {
        let mut item = PickUpScript {
            item_name: "Knife".to_string(),
            item_type: SpawnedObjectType::None,
            can_be_picked_up: true,
            can_be_dropped: true,
            picked_up: true,
            in_yandere_hands: true,
            in_inventory: true,
            ..Default::default()
        };
        let mut yandere = YandereScript::new();
        yandere.inventory.push("Knife".to_string());
        yandere.current_item = Some("Knife".to_string());

        assert!(item.drop(&mut yandere));
        assert!(!item.in_yandere_hands);
        assert!(item.dropped);
        assert_eq!(yandere.current_item, None);
    }

    #[test]
    fn inventory_full_prevents_pickup() {
        let mut item = PickUpScript {
            item_name: "Knife".to_string(),
            item_type: SpawnedObjectType::None,
            can_be_picked_up: true,
            ..Default::default()
        };
        let mut yandere = YandereScript::new();
        yandere.inventory.push("Other".to_string());
        yandere.max_inventory_slots = 1;

        assert!(!item.pick_up(&mut yandere));
    }

    #[test]
    fn equip_unequip_weapon() {
        let mut item = PickUpScript {
            item_name: "Knife".to_string(),
            item_type: SpawnedObjectType::None,
            in_inventory: true,
            ..Default::default()
        };
        let mut yandere = YandereScript::new();
        yandere.inventory.push("Knife".to_string());

        assert!(item.equip(&mut yandere));
        assert_eq!(yandere.equipped_weapon, Some("Knife".to_string()));

        item.unequip(&mut yandere);
        assert_eq!(yandere.equipped_weapon, None);
    }

    #[test]
    fn blood_and_cleaning() {
        let mut item = PickUpScript {
            can_be_cleaned: true,
            ..Default::default()
        };

        item.add_blood(50.0);
        assert!(item.bloody);
        assert!(item.evidence);
        assert_eq!(item.blood_amount, 50.0);

        assert!(!item.clean_blood(0.1, 10.0));
        assert!(item.bloody);

        assert!(item.clean_blood(10.0, 10.0));
        assert!(!item.bloody);
        assert_eq!(item.blood_amount, 0.0);
        assert!(!item.evidence);
    }

    #[test]
    fn incineration() {
        let mut item = PickUpScript {
            can_be_incinerated: true,
            ..Default::default()
        };

        assert!(item.start_incineration());
        assert_eq!(item.incinerate_timer, 5.0);

        assert!(!item.update_incineration(0.1));
        assert!(item.update_incineration(5.0));
    }

    #[test]
    fn evidence_marking() {
        let mut item = PickUpScript::default();

        item.mark_murder_weapon();
        assert!(item.murder_weapon);
        assert!(item.evidence);
        assert!(item.suspicious);

        item.clear_evidence();
        assert!(!item.murder_weapon);
        assert!(!item.evidence);
        assert!(!item.suspicious);
    }
}