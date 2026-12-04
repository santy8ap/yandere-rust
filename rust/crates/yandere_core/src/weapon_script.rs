//! Port of `WeaponScript` — the weapon behavior system.
//!
//! The original handles weapon animations, blood effects, sound effects,
//! and weapon-specific behavior. It manages blood sprays, outlines,
//! audio clips, and weapon state.

use serde::{Deserialize, Serialize};

use crate::enums::{SpawnedObjectType, WeaponType};
use crate::yandere_script::YandereScript;

/// Type of hit for sound/effect variation.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum HitType {
    Stab,
    Slash,
    Blunt,
    Headshot,
}

/// WeaponScript — manages weapon behavior, effects, and animations.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct WeaponScript {
    // ===== Visual Effects =====
    pub short_blood_spray: Vec<u64>,
    pub blood_spray: Vec<u64>,
    pub outline: Vec<u64>,
    pub scythe_parts: Vec<u64>,

    // ===== Weapon Identity =====
    pub weapon_type: WeaponType,
    pub item_type: SpawnedObjectType,
    pub weapon_name: String,
    pub weapon_id: i32,

    // ===== State =====
    pub equipped: bool,
    pub active: bool,
    pub concealed: bool,
    pub bloody: bool,
    pub blood_amount: f32,
    pub suspicious: bool,
    pub evidence: bool,
    pub murder_weapon: bool,

    // ===== Animation =====
    pub current_animation: String,
    pub animation_speed: f32,
    pub can_attack: bool,
    pub attack_cooldown: f32,

    // ===== Blood Effects =====
    pub short_blood_spray_particles: Vec<u64>,
    pub blood_spray_particles: Vec<u64>,
    pub blood_spray_timer: f32,
    pub blood_spray_interval: f32,

    // ===== Audio =====
    pub swing_clips: Vec<u64>,
    pub hit_clips: Vec<u64>,
    pub stab_clips: Vec<u64>,
    pub slash_clips: Vec<u64>,
    pub unsheath_clips: Vec<u64>,
    pub sheath_clips: Vec<u64>,
    pub blood_spray_sound: u64,
    pub hit_sound_volume: f32,
    pub swing_sound_volume: f32,

    // ===== Outline =====
    pub outline_scripts: Vec<u64>,
    pub outline_color: u32,
    pub outline_width: f32,

    // ===== Weapon State =====
    pub weapon_durability: f32,
    pub max_durability: f32,
    pub sharpness: f32,
    pub weight: f32,
    pub range: f32,
    pub damage: f32,

    // ===== Timers =====
    pub swing_timer: f32,
    pub hit_timer: f32,
    pub sheath_timer: f32,
    pub unsheath_timer: f32,
    pub blood_effect_timer: f32,

    // ===== References =====
    pub yandere: Option<usize>,
    pub student_manager: Option<usize>,
    pub blood_parent: Option<usize>,
    pub blood_effect: Option<usize>,
    pub trail_effect: Option<usize>,
    pub scythe_effect: Option<usize>,
}

impl WeaponScript {
    pub fn new() -> Self {
        Self::default()
    }

    // ===== Initialization =====

    /// Initialize weapon with default values.
    pub fn start(&mut self) {
        self.equipped = false;
        self.active = false;
        self.concealed = false;
        self.bloody = false;
        self.blood_amount = 0.0;
        self.suspicious = false;
        self.evidence = false;
        self.murder_weapon = false;

        self.animation_speed = 1.0;
        self.can_attack = true;
        self.attack_cooldown = 0.5;

        self.blood_spray_interval = 0.1;
        self.blood_spray_timer = 0.0;

        self.hit_sound_volume = 1.0;
        self.swing_sound_volume = 1.0;

        self.weapon_durability = 100.0;
        self.max_durability = 100.0;
        self.sharpness = 1.0;
        self.weight = 1.0;
        self.range = 1.5;
        self.damage = 10.0;

        self.swing_timer = 0.0;
        self.hit_timer = 0.0;
        self.sheath_timer = 0.0;
        self.unsheath_timer = 0.0;
        self.blood_effect_timer = 0.0;
    }

    // ===== Equipment =====

    /// Equip the weapon.
    pub fn equip(&mut self) {
        self.equipped = true;
        self.active = true;
        self.can_attack = true;
        self.unsheath_timer = 0.5;
        self.play_unsheath_sound();
    }

    /// Unequip the weapon.
    pub fn unequip(&mut self) {
        self.equipped = false;
        self.active = false;
        self.sheath_timer = 0.5;
        self.play_sheath_sound();
    }

    /// Toggle concealment.
    pub fn toggle_conceal(&mut self) {
        self.concealed = !self.concealed;
    }

    // ===== Combat =====

    /// Attempt to attack.
    pub fn attack(&mut self) -> bool {
        if !self.can_attack || self.attack_cooldown > 0.0 {
            return false;
        }

        self.can_attack = false;
        self.attack_cooldown = 0.5;
        self.swing_timer = 0.3;
        self.play_swing_sound();
        true
    }

    /// Update attack state.
    pub fn update_attack(&mut self, dt: f32) -> bool {
        if self.attack_cooldown > 0.0 {
            self.attack_cooldown -= dt;
            if self.attack_cooldown <= 0.0 {
                self.can_attack = true;
            }
        }

        if self.swing_timer > 0.0 {
            self.swing_timer -= dt;
        }

        false
    }

    /// Register a hit on a target.
    pub fn hit(&mut self, target_id: usize, hit_type: HitType) {
        self.hit_timer = 0.2;
        self.play_hit_sound(hit_type);
        self.spawn_blood_effect();
        self.weapon_durability = (self.weapon_durability - 5.0).max(0.0);
        self.add_blood(20.0);
    }

    // ===== Blood Effects =====

    /// Add blood to weapon.
    pub fn add_blood(&mut self, amount: f32) {
        self.bloody = true;
        self.blood_amount = (self.blood_amount + amount).min(100.0);
    }

    /// Spawn blood spray effect.
    pub fn spawn_blood_effect(&mut self) {
        self.blood_spray_timer = self.blood_spray_interval;
        self.blood_effect_timer = 1.0;
    }

    /// Update blood spray particles.
    pub fn update_blood_effects(&mut self, dt: f32) {
        if self.blood_spray_timer > 0.0 {
            self.blood_spray_timer -= dt;
            if self.blood_spray_timer <= 0.0 {
                self.blood_spray_timer = self.blood_spray_interval;
            }
        }

        if self.blood_effect_timer > 0.0 {
            self.blood_effect_timer -= dt;
        }
    }

    /// Wash blood off weapon.
    pub fn wash_blood(&mut self) {
        self.bloody = false;
        self.blood_amount = 0.0;
    }

    // ===== Audio =====

    /// Play swing sound.
    pub fn play_swing_sound(&mut self) {
        // Engine should play random clip from swing_clips
    }

    /// Play hit sound based on type.
    pub fn play_hit_sound(&mut self, hit_type: HitType) {
        // Engine should play appropriate clip
    }

    /// Play unsheath sound.
    pub fn play_unsheath_sound(&mut self) {
        // Engine should play random clip from unsheath_clips
    }

    /// Play sheath sound.
    pub fn play_sheath_sound(&mut self) {
        // Engine should play random clip from sheath_clips
    }

    // ===== Outline =====

    /// Enable/disable outline.
    pub fn set_outline(&mut self, enabled: bool) {
        // Engine should enable/disable outline scripts
    }

    /// Set outline color.
    pub fn set_outline_color(&mut self, color: u32) {
        self.outline_color = color;
    }

    // ===== Durability =====

    /// Damage weapon durability.
    pub fn damage_durability(&mut self, amount: f32) {
        self.weapon_durability = (self.weapon_durability - amount).max(0.0);
    }

    /// Repair weapon.
    pub fn repair(&mut self) {
        self.weapon_durability = self.max_durability;
    }

    // ===== Blood Evidence =====

    /// Mark as murder weapon.
    pub fn mark_murder_weapon(&mut self) {
        self.murder_weapon = true;
        self.evidence = true;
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

    // ===== Update =====

    /// Update all timers and effects.
    pub fn update(&mut self, dt: f32) {
        if self.attack_cooldown > 0.0 {
            self.attack_cooldown -= dt;
        }

        if self.swing_timer > 0.0 {
            self.swing_timer -= dt;
        }

        if self.unsheath_timer > 0.0 {
            self.unsheath_timer -= dt;
        }
        if self.sheath_timer > 0.0 {
            self.sheath_timer -= dt;
        }

        if self.hit_timer > 0.0 {
            self.hit_timer -= dt;
        }

        self.update_blood_effects(dt);

        if self.blood_effect_timer > 0.0 {
            self.blood_effect_timer -= dt;
                }
    }

    /// Check if weapon is broken.
    pub fn is_broken(&self) -> bool {
        self.weapon_durability <= 0.0
    }
}

// Close impl WeaponScript before test module

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn weapon_equip_unequip() {
        let mut weapon = WeaponScript::new();
        weapon.weapon_name = "Katana".to_string();

        assert!(!weapon.equipped);
        weapon.equip();
        assert!(weapon.equipped);
        assert!(weapon.active);

        weapon.unequip();
        assert!(!weapon.equipped);
        assert!(!weapon.active);
    }

    #[test]
    fn attack_cooldown() {
        let mut weapon = WeaponScript::new();
        weapon.equip();

        assert!(weapon.attack());
        assert!(!weapon.can_attack);
        assert!(weapon.attack_cooldown > 0.0);

        // Not ready yet
        weapon.update_attack(0.1);
        assert!(!weapon.can_attack);

        // Cooldown passed
        weapon.update_attack(0.5);
        assert!(weapon.can_attack);
    }

    #[test]
    fn hit_registers_blood_and_durability() {
        let mut weapon = WeaponScript::new();
        weapon.equip();
        weapon.max_durability = 100.0;
        weapon.weapon_durability = 100.0;

        weapon.hit(1, HitType::Stab);

        assert!(weapon.bloody);
        assert!(weapon.blood_amount > 0.0);
        assert!(weapon.weapon_durability < 100.0);
    }

    #[test]
    fn blood_wash() {
        let mut weapon = WeaponScript::new();
        weapon.add_blood(50.0);
        assert!(weapon.bloody);

        weapon.wash_blood();
        assert!(!weapon.bloody);
        assert_eq!(weapon.blood_amount, 0.0);
    }

    #[test]
    fn durability_and_repair() {
        let mut weapon = WeaponScript::new();
        weapon.max_durability = 100.0;
        weapon.weapon_durability = 100.0;

        weapon.damage_durability(30.0);
        assert_eq!(weapon.weapon_durability, 70.0);

        weapon.repair();
        assert_eq!(weapon.weapon_durability, 100.0);
    }

    #[test]
    fn evidence_marking() {
        let mut weapon = WeaponScript::new();

        weapon.mark_murder_weapon();
        assert!(weapon.murder_weapon);
        assert!(weapon.evidence);

        weapon.clear_evidence();
        assert!(!weapon.murder_weapon);
        assert!(!weapon.evidence);
    }

    #[test]
    fn weapon_broken() {
        let mut weapon = WeaponScript::new();
        weapon.max_durability = 100.0;
        weapon.weapon_durability = 0.0;

        assert!(weapon.is_broken());

        weapon.repair();
        assert!(!weapon.is_broken());
    }
}