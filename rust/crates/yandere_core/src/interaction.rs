//! Port of student interaction types (`StudentInteractionType`).
//!
//! The original tracks how each student is currently interacting with the
//! player (following, gossiping, club activities, ...).  This port keeps the
//! type and a small per-student interaction record.

use serde::{Deserialize, Serialize};

use crate::enums::StudentInteractionType;

/// A student's current interaction with the player.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct StudentInteraction {
    pub student_id: usize,
    pub ty: StudentInteractionType,
    /// Time remaining before the interaction ends (seconds).
    pub duration: f32,
}

impl StudentInteraction {
    pub fn new(student_id: usize, ty: StudentInteractionType, duration: f32) -> Self {
        Self {
            student_id,
            ty,
            duration,
        }
    }

    pub fn tick(&mut self, dt: f32) {
        self.duration = (self.duration - dt).max(0.0);
    }

    pub fn is_finished(&self) -> bool {
        self.duration <= 0.0
    }
}

/// Tracks all active student-player interactions.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct InteractionSystem {
    interactions: Vec<StudentInteraction>,
}

impl InteractionSystem {
    pub fn new() -> Self {
        Self {
            interactions: Vec::new(),
        }
    }

    pub fn start(&mut self, student_id: usize, ty: StudentInteractionType, duration: f32) {
        // Replace any existing interaction for this student.
        self.interactions.retain(|i| i.student_id != student_id);
        self.interactions
            .push(StudentInteraction::new(student_id, ty, duration));
    }

    pub fn end(&mut self, student_id: usize) {
        self.interactions.retain(|i| i.student_id != student_id);
    }

    pub fn get(&self, student_id: usize) -> Option<&StudentInteraction> {
        self.interactions
            .iter()
            .find(|i| i.student_id == student_id)
    }

    pub fn tick(&mut self, dt: f32) {
        for i in &mut self.interactions {
            i.tick(dt);
        }
        self.interactions.retain(|i| !i.is_finished());
    }

    pub fn count(&self) -> usize {
        self.interactions.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::enums::StudentInteractionType;

    #[test]
    fn start_and_get() {
        let mut sys = InteractionSystem::new();
        sys.start(1, StudentInteractionType::FollowingPlayer, 5.0);
        assert_eq!(
            sys.get(1).map(|i| i.ty),
            Some(StudentInteractionType::FollowingPlayer)
        );
    }

    #[test]
    fn replace_existing() {
        let mut sys = InteractionSystem::new();
        sys.start(1, StudentInteractionType::Gossiping, 10.0);
        sys.start(1, StudentInteractionType::FollowingPlayer, 5.0);
        assert_eq!(sys.count(), 1);
        assert_eq!(
            sys.get(1).map(|i| i.ty),
            Some(StudentInteractionType::FollowingPlayer)
        );
    }

    #[test]
    fn tick_removes_finished() {
        let mut sys = InteractionSystem::new();
        sys.start(1, StudentInteractionType::Bye, 0.5);
        sys.tick(1.0);
        assert_eq!(sys.count(), 0);
    }
}
