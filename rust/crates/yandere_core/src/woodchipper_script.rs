//! Port of `WoodChipperScript` — corpse disposal via wood chipper.
//!
//! The original handles feeding corpses into a wood chipper to destroy evidence.

use serde::{Deserialize, Serialize};
use crate::yandere_script::YandereScript;

/// WoodChipperScript — manages the wood chipper for corpse disposal.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct WoodChipperScript {
    pub is_active: bool,
    pub is_chipping: bool,
    pub chip_timer: f32,
    pub chip_duration: f32,
    pub corpses_chipped: usize,
    pub body_parts_chipped: usize,
    pub evidence_destroyed: bool,
    pub chip_particle_id: Option<usize>,
    pub chip_sound_id: Option<usize>,
    pub yandere_id: Option<usize>,
    pub requires_cover: bool, // Must be covered (e.g., with tarp)
    pub cover_active: bool,
}

impl WoodChipperScript {
    pub fn new() -> Self {
        Self {
            is_active: false,
            is_chipping: false,
            chip_timer: 0.0,
            chip_duration: 15.0,
            corpses_chipped: 0,
            body_parts_chipped: 0,
            evidence_destroyed: false,
            chip_particle_id: None,
            chip_sound_id: None,
            yandere_id: None,
            requires_cover: true,
            cover_active: false,
        }
    }

    pub fn start(&mut self) {
        self.is_active = true;
        self.is_chipping = false;
        self.cover_active = false;
    }

    /// Deploy cover (tarp) over wood chipper.
    pub fn deploy_cover(&mut self) {
        self.cover_active = true;
    }

    /// Attempt to chip a corpse.
    pub fn chip_corpse(&mut self, _corpse_id: usize, yandere: &mut YandereScript) -> bool {
        if !self.is_active || self.is_chipping || (self.requires_cover && !self.cover_active) { return false; }
        self.is_chipping = true;
        self.chip_timer = self.chip_duration;
        self.corpses_chipped += 1;
        yandere.add_bloodiness(-10.0);
        true
    }

    /// Attempt to chip a body part.
    pub fn chip_body_part(&mut self, _part_id: usize) -> bool {
        if !self.is_active || self.is_chipping || (self.requires_cover && !self.cover_active) { return false; }
        self.is_chipping = true;
        self.chip_timer = self.chip_duration / 2.0;
        self.body_parts_chipped += 1;
        true
    }

    pub fn update(&mut self, dt: f32) {
        if self.is_chipping {
            self.chip_timer -= dt;
            if self.chip_timer <= 0.0 {
                self.is_chipping = false;
                self.evidence_destroyed = true;
            }
        }
    }

    pub fn can_chip(&self) -> bool {
        self.is_active && !self.is_chipping && (!self.requires_cover || self.cover_active)
    }
}

impl Default for WoodChipperScript { fn default() -> Self { Self::new() } }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn woodchipper_requires_cover() {
        let mut chipper = WoodChipperScript::new();
        chipper.start();
        chipper.requires_cover = true;
        chipper.cover_active = false;
        let mut yandere = YandereScript::new();
        assert!(!chipper.chip_corpse(1, &mut yandere)); // Should fail without cover
        chipper.deploy_cover();
        assert!(chipper.chip_corpse(1, &mut yandere)); // Should succeed with cover
    }
}