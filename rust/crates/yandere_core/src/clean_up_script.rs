//! Port of `CleanUpScript` — general cleanup of evidence.
//!
//! The original handles disposing of evidence, cleaning up crime scenes,
//! and managing cleanup tasks.

use crate::yandere_script::YandereScript;
use serde::{Deserialize, Serialize};

/// Type of cleanup task.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum CleanupType {
    BloodPool,
    Corpse,
    BodyPart,
    Weapon,
    BloodyUniform,
    Footprints,
    Fingerprints,
    DismemberedParts,
}

/// CleanUpScript — manages general cleanup operations.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct CleanUpScript {
    pub active_cleanup: Option<CleanupType>,
    pub cleanup_timer: f32,
    pub cleanup_duration: f32,
    pub evidence_disposed: usize,
    pub cleanup_complete: bool,
    pub gloves_equipped: bool,
    pub trash_bags: usize,
    pub yandere_id: Option<usize>,
    pub blood_cleaner_id: Option<usize>,
    pub incinerator_id: Option<usize>,
    pub woodchipper_id: Option<usize>,
}

impl CleanUpScript {
    pub fn new() -> Self {
        Self {
            active_cleanup: None,
            cleanup_timer: 0.0,
            cleanup_duration: 30.0,
            evidence_disposed: 0,
            cleanup_complete: false,
            gloves_equipped: false,
            trash_bags: 3,
            yandere_id: None,
            blood_cleaner_id: None,
            incinerator_id: None,
            woodchipper_id: None,
        }
    }

    pub fn start(&mut self) {
        self.active_cleanup = None;
        self.cleanup_complete = false;
    }

    pub fn equip_gloves(&mut self) {
        self.gloves_equipped = true;
    }
    pub fn unequip_gloves(&mut self) {
        self.gloves_equipped = false;
    }

    /// Start a cleanup task.
    pub fn start_cleanup(
        &mut self,
        cleanup_type: CleanupType,
        yandere: &mut YandereScript,
    ) -> bool {
        if !self.can_cleanup() {
            return false;
        }
        self.active_cleanup = Some(cleanup_type);
        self.cleanup_timer = self.cleanup_duration;
        self.cleanup_complete = false;
        yandere.add_bloodiness(-2.0);
        true
    }

    /// Update cleanup progress.
    pub fn update(&mut self, dt: f32, yandere: &mut YandereScript) {
        if let Some(cleanup_type) = self.active_cleanup {
            self.cleanup_timer -= dt;
            if self.cleanup_timer <= 0.0 {
                self.complete_cleanup(cleanup_type, yandere);
            }
        }
    }

    fn complete_cleanup(&mut self, cleanup_type: CleanupType, yandere: &mut YandereScript) {
        match cleanup_type {
            CleanupType::BloodPool => { /* hand off to blood cleaner */ }
            CleanupType::Corpse => { /* hand off to incinerator/woodchipper */ }
            CleanupType::BodyPart => { /* hand off to incinerator/woodchipper */ }
            CleanupType::Weapon => { /* hand off to blood cleaner */ }
            CleanupType::BloodyUniform => { /* hand off to blood cleaner */ }
            CleanupType::Footprints => { /* clean footprints */ }
            CleanupType::Fingerprints => { /* wipe fingerprints */ }
            CleanupType::DismemberedParts => { /* hand off to incinerator/woodchipper */ }
        }
        self.evidence_disposed += 1;
        self.trash_bags = self.trash_bags.saturating_sub(1);
        self.active_cleanup = None;
        self.cleanup_complete = true;
    }

    pub fn can_cleanup(&self) -> bool {
        self.gloves_equipped && self.trash_bags > 0 && self.active_cleanup.is_none()
    }
}

impl Default for CleanUpScript {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn cleanup_requires_gloves_and_bags() {
        let mut cleanup = CleanUpScript::new();
        let mut yandere = YandereScript::new();
        assert!(!cleanup.start_cleanup(CleanupType::BloodPool, &mut yandere)); // No gloves
        cleanup.trash_bags = 0;
        cleanup.equip_gloves();
        assert!(!cleanup.start_cleanup(CleanupType::BloodPool, &mut yandere)); // No bags
        cleanup.trash_bags = 1;
        assert!(cleanup.start_cleanup(CleanupType::BloodPool, &mut yandere));
        assert_eq!(cleanup.trash_bags, 1);
        assert!(!cleanup.start_cleanup(CleanupType::Weapon, &mut yandere));
        cleanup.update(cleanup.cleanup_duration, &mut yandere);
        assert_eq!(cleanup.trash_bags, 0);
        assert_eq!(cleanup.evidence_disposed, 1);
        cleanup.update(1.0, &mut yandere);
        assert_eq!(cleanup.evidence_disposed, 1);
    }
}
