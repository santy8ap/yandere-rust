//! Port of `BloodCleanerScript` — cleaning blood pools and stains.
//!
//! The original handles mopping up blood, cleaning weapons, and removing blood evidence.

use serde::{Deserialize, Serialize};
use crate::yandere_script::YandereScript;

/// BloodCleanerScript — manages cleaning blood evidence.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct BloodCleanerScript {
    pub is_cleaning: bool,
    pub clean_timer: f32,
    pub clean_duration: f32,
    pub mop_equipped: bool,
    pub bucket_equipped: bool,
    pub bleach_equipped: bool,
    pub blood_pools_cleaned: usize,
    pub bloody_weapons_cleaned: usize,
    pub bloody_uniforms_cleaned: usize,
    pub blood_parent_id: Option<usize>,
    pub yandere_id: Option<usize>,
    pub cleaning_sound_id: Option<usize>,
}

impl BloodCleanerScript {
    pub fn new() -> Self {
        Self {
            is_cleaning: false,
            clean_timer: 0.0,
            clean_duration: 5.0,
            mop_equipped: false,
            bucket_equipped: false,
            bleach_equipped: false,
            blood_pools_cleaned: 0,
            bloody_weapons_cleaned: 0,
            bloody_uniforms_cleaned: 0,
            blood_parent_id: None,
            yandere_id: None,
            cleaning_sound_id: None,
        }
    }

    pub fn start(&mut self) {
        self.is_cleaning = false;
    }

    /// Equip mop for cleaning.
    pub fn equip_mop(&mut self) { self.mop_equipped = true; }
    pub fn unequip_mop(&mut self) { self.mop_equipped = false; }

    /// Equip bucket.
    pub fn equip_bucket(&mut self) { self.bucket_equipped = true; }
    pub fn unequip_bucket(&mut self) { self.bucket_equipped = false; }

    /// Equip bleach for thorough cleaning.
    pub fn equip_bleach(&mut self) { self.bleach_equipped = true; }
    pub fn unequip_bleach(&mut self) { self.bleach_equipped = false; }

    /// Clean a blood pool.
    pub fn clean_blood_pool(&mut self, _pool_id: usize, yandere: &mut YandereScript) -> bool {
        if !self.mop_equipped || !self.bucket_equipped { return false; }
        self.is_cleaning = true;
        self.clean_timer = self.clean_duration;
        self.blood_pools_cleaned += 1;
        yandere.add_bloodiness(-5.0);
        true
    }

    /// Clean a bloody weapon.
    pub fn clean_weapon(&mut self, _weapon_id: usize, yandere: &mut YandereScript) -> bool {
        if !self.bucket_equipped { return false; }
        self.is_cleaning = true;
        self.clean_timer = self.clean_duration / 2.0;
        self.bloody_weapons_cleaned += 1;
        yandere.bloody_weapon = false;
        true
    }

    /// Clean bloody uniform (change clothes).
    pub fn clean_uniform(&mut self, yandere: &mut YandereScript) -> bool {
        if !self.bleach_equipped { return false; }
        self.is_cleaning = true;
        self.clean_timer = self.clean_duration * 2.0;
        self.bloody_uniforms_cleaned += 1;
        yandere.bloody_uniform = false;
        yandere.wash_blood();
        true
    }

    pub fn update(&mut self, dt: f32) {
        if self.is_cleaning {
            self.clean_timer -= dt;
            if self.clean_timer <= 0.0 { self.is_cleaning = false; }
        }
    }

    pub fn has_cleaning_supplies(&self) -> bool {
        self.mop_equipped && self.bucket_equipped
    }
}

impl Default for BloodCleanerScript { fn default() -> Self { Self::new() } }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn blood_cleaner_requires_supplies() {
        let mut cleaner = BloodCleanerScript::new();
        let mut yandere = YandereScript::new();
        yandere.bloody_uniform = true; yandere.bloody_weapon = true;
        assert!(!cleaner.clean_blood_pool(1, &mut yandere)); // No mop/bucket
        cleaner.equip_mop(); cleaner.equip_bucket();
        assert!(cleaner.clean_blood_pool(1, &mut yandere));
        assert_eq!(cleaner.blood_pools_cleaned, 1);
    }

    #[test]
    fn bleach_cleans_uniform() {
        let mut cleaner = BloodCleanerScript::new();
        let mut yandere = YandereScript::new();
        yandere.bloody_uniform = true;
        cleaner.equip_bleach();
        assert!(cleaner.clean_uniform(&mut yandere));
        assert!(!yandere.bloody_uniform);
        assert!(!yandere.bloody_weapon); // wash_blood cleans both
    }
}