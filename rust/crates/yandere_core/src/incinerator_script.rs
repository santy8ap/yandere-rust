//! Port of `IncineratorScript` — corpse disposal via incinerator.
//!
//! The original handles burning corpses and body parts to destroy evidence.

use serde::{Deserialize, Serialize};
use crate::yandere_script::YandereScript;

/// IncineratorScript — manages the incinerator for corpse disposal.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct IncineratorScript {
    pub is_active: bool,
    pub is_burning: bool,
    pub burn_timer: f32,
    pub burn_duration: f32,
    pub corpses_burned: usize,
    pub body_parts_burned: usize,
    pub evidence_destroyed: bool,
    pub smoke_particle_id: Option<usize>,
    pub fire_sound_id: Option<usize>,
    pub yandere_id: Option<usize>,
}

impl IncineratorScript {
    pub fn new() -> Self {
        Self {
            is_active: false,
            is_burning: false,
            burn_timer: 0.0,
            burn_duration: 10.0,
            corpses_burned: 0,
            body_parts_burned: 0,
            evidence_destroyed: false,
            smoke_particle_id: None,
            fire_sound_id: None,
            yandere_id: None,
        }
    }

    pub fn start(&mut self) {
        self.is_active = true;
        self.is_burning = false;
    }

    /// Attempt to burn a corpse.
    pub fn burn_corpse(&mut self, _corpse_id: usize, yandere: &mut YandereScript) -> bool {
        if !self.is_active || self.is_burning { return false; }
        self.is_burning = true;
        self.burn_timer = self.burn_duration;
        self.corpses_burned += 1;
        yandere.add_bloodiness(-10.0); // Reduce bloodiness slightly
        true
    }

    /// Attempt to burn a body part.
    pub fn burn_body_part(&mut self, _part_id: usize) -> bool {
        if !self.is_active || self.is_burning { return false; }
        self.is_burning = true;
        self.burn_timer = self.burn_duration / 2.0;
        self.body_parts_burned += 1;
        true
    }

    pub fn update(&mut self, dt: f32) {
        if self.is_burning {
            self.burn_timer -= dt;
            if self.burn_timer <= 0.0 {
                self.is_burning = false;
                self.evidence_destroyed = true;
            }
        }
    }

    pub fn can_burn(&self) -> bool {
        self.is_active && !self.is_burning
    }
}

impl Default for IncineratorScript { fn default() -> Self { Self::new() } }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn incinerator_burn_corpse() {
        let mut incinerator = IncineratorScript::new();
        incinerator.start();
        let mut yandere = YandereScript::new();
        assert!(incinerator.burn_corpse(1, &mut yandere));
        assert!(incinerator.is_burning);
        assert_eq!(incinerator.corpses_burned, 1);
    }
}