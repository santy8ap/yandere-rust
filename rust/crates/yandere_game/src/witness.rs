//! Integration of `yandere_core::witness::WitnessSystem` with Bevy.
//!
//! Tracks what students have seen (murder, corpse, blood, weapon, ...) and
//! whether they've reported it.

use bevy::prelude::*;

use yandere_core::enums::StudentWitnessType;
use yandere_core::witness::WitnessSystem;

#[derive(Resource, Default)]
pub struct StudentWitnesses(pub WitnessSystem);

pub struct WitnessPlugin;

impl Plugin for WitnessPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<StudentWitnesses>();
    }
}

impl StudentWitnesses {
    pub fn witness(&mut self, student_id: usize, ty: StudentWitnessType) {
        self.0.witness(student_id, ty);
    }

    pub fn mark_reported(&mut self, student_id: usize) {
        self.0.mark_reported(student_id);
    }

    pub fn unreported_count(&self) -> usize {
        self.0.unreported().len()
    }

    pub fn count(&self) -> usize {
        self.0.count()
    }
}
