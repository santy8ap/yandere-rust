//! Port of `BodyHidingLockerScript` — hiding corpses in lockers.
//!
//! The original handles stuffing corpses and body parts into school lockers
//! to hide them from police and students.

use serde::{Deserialize, Serialize};
use crate::yandere_script::YandereScript;

/// BodyHidingLockerScript — manages hiding bodies in lockers.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct BodyHidingLockerScript {
    pub locker_id: usize,
    pub is_occupied: bool,
    pub corpse_hidden: bool,
    pub body_parts_hidden: usize,
    pub max_body_parts: usize,
    pub locker_locked: bool,
    pub key_required: bool,
    pub suspicion_level: f32,
    pub yandere_id: Option<usize>,
    pub student_manager_id: Option<usize>,
}

impl BodyHidingLockerScript {
    pub fn new(locker_id: usize) -> Self {
        Self {
            locker_id,
            is_occupied: false,
            corpse_hidden: false,
            body_parts_hidden: 0,
            max_body_parts: 6,
            locker_locked: false,
            key_required: false,
            suspicion_level: 0.0,
            yandere_id: None,
            student_manager_id: None,
        }
    }

    pub fn start(&mut self) {
        self.is_occupied = false;
        self.corpse_hidden = false;
        self.body_parts_hidden = 0;
        self.locker_locked = false;
        self.suspicion_level = 0.0;
    }

    /// Hide a corpse in the locker.
    pub fn hide_corpse(&mut self, _corpse_id: usize, yandere: &mut YandereScript) -> bool {
        if self.is_occupied || self.corpse_hidden { return false; }
        self.is_occupied = true;
        self.corpse_hidden = true;
        self.locker_locked = true;
        self.key_required = true;
        self.suspicion_level = 10.0;
        yandere.add_bloodiness(-15.0);
        true
    }

    /// Hide body parts in the locker.
    pub fn hide_body_parts(&mut self, count: usize, yandere: &mut YandereScript) -> bool {
        if self.body_parts_hidden + count > self.max_body_parts { return false; }
        self.body_parts_hidden += count;
        self.is_occupied = true;
        self.locker_locked = true;
        self.key_required = true;
        self.suspicion_level += 5.0 * count as f32;
        yandere.add_bloodiness(-5.0 * count as f32);
        true
    }

    /// Check if locker is suspicious (students might investigate).
    pub fn check_suspicion(&self, student_persona: crate::enums::PersonaType) -> bool {
        match student_persona {
            crate::enums::PersonaType::Heroic => self.suspicion_level > 15.0,
            crate::enums::PersonaType::TeachersPet => self.suspicion_level > 20.0,
            crate::enums::PersonaType::Spiteful => self.suspicion_level > 10.0,
            crate::enums::PersonaType::Loner => self.suspicion_level > 25.0,
            crate::enums::PersonaType::SocialButterfly => self.suspicion_level > 30.0,
            _ => self.suspicion_level > 20.0,
        }
    }

    /// Student investigates locker.
    pub fn investigate(&mut self) -> Option<usize> {
        if self.is_occupied && !self.locker_locked {
            self.corpse_hidden = false;
            self.body_parts_hidden = 0;
            self.is_occupied = false;
            Some(self.locker_id)
        } else { None }
    }

    /// Unlock locker (with key).
    pub fn unlock(&mut self, has_key: bool) -> bool {
        if has_key { self.locker_locked = false; self.key_required = false; true } else { false }
    }

    /// Lock locker.
    pub fn lock(&mut self) { self.locker_locked = true; self.key_required = true; }

    pub fn update(&mut self, _dt: f32) {
        // Suspicion decreases over time if not investigated
        self.suspicion_level = (self.suspicion_level - 0.1).max(0.0);
    }

    pub fn is_empty(&self) -> bool {
        !self.is_occupied && !self.corpse_hidden && self.body_parts_hidden == 0
    }

    pub fn get_contents(&self) -> (bool, usize) {
        (self.corpse_hidden, self.body_parts_hidden)
    }
}

impl Default for BodyHidingLockerScript {
    fn default() -> Self { Self::new(0) }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn locker_hides_corpse() {
        let mut locker = BodyHidingLockerScript::new(1);
        locker.start();
        let mut yandere = YandereScript::new();
        assert!(locker.hide_corpse(1, &mut yandere));
        assert!(locker.is_occupied);
        assert!(locker.corpse_hidden);
        assert!(locker.locker_locked);
    }

    #[test]
    fn locker_hides_body_parts() {
        let mut locker = BodyHidingLockerScript::new(2);
        locker.start();
        let mut yandere = YandereScript::new();
        assert!(locker.hide_body_parts(3, &mut yandere));
        assert_eq!(locker.body_parts_hidden, 3);
    }

    #[test]
    fn locker_max_parts() {
        let mut locker = BodyHidingLockerScript::new(3);
        locker.start();
        let mut yandere = YandereScript::new();
        assert!(locker.hide_body_parts(6, &mut yandere));
        assert!(!locker.hide_body_parts(1, &mut yandere)); // Max reached
    }

    #[test]
    fn suspicion_check() {
        let mut locker = BodyHidingLockerScript::new(4);
        locker.start();
        locker.suspicion_level = 20.0;
        assert!(locker.check_suspicion(crate::enums::PersonaType::Heroic));
        assert!(!locker.check_suspicion(crate::enums::PersonaType::SocialButterfly));
    }
}