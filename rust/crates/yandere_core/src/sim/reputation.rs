//! The player's standing with the student body: one number in
//! `[-100, 100]` that witness reactions push around.

use serde::{Deserialize, Serialize};

use super::awareness::{AwarenessChange, AwarenessState};

pub const MIN_REPUTATION: f32 = -100.0;
pub const MAX_REPUTATION: f32 = 100.0;

/// Cost of a new witness becoming scared of the player.
pub const SCARED_WITNESS_PENALTY: f32 = -5.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Standing {
    Beloved,
    Liked,
    Neutral,
    Distrusted,
    Feared,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Reputation(f32);

impl Reputation {
    pub fn new(value: f32) -> Self {
        Self(value.clamp(MIN_REPUTATION, MAX_REPUTATION))
    }

    pub fn value(self) -> f32 {
        self.0
    }

    /// Adds `delta`, clamped to the valid range, and returns the new value.
    pub fn apply(&mut self, delta: f32) -> f32 {
        self.0 = (self.0 + delta).clamp(MIN_REPUTATION, MAX_REPUTATION);
        self.0
    }

    pub fn standing(self) -> Standing {
        match self.0 {
            v if v >= 60.0 => Standing::Beloved,
            v if v >= 20.0 => Standing::Liked,
            v if v > -20.0 => Standing::Neutral,
            v if v > -60.0 => Standing::Distrusted,
            _ => Standing::Feared,
        }
    }
}

/// Reputation change caused by one NPC's state transition.
///
/// Only a *new* scare costs reputation.  Calming down doesn't give it back
/// (the witness still talks), and the same witness getting scared again the
/// same day costs nothing extra.
pub fn reputation_delta(change: &AwarenessChange) -> f32 {
    if change.to == AwarenessState::Scared && !change.repeat_scare {
        SCARED_WITNESS_PENALTY
    } else {
        0.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::awareness::Stimulus;

    fn change(to: AwarenessState, repeat_scare: bool) -> AwarenessChange {
        AwarenessChange {
            from: AwarenessState::Calm,
            to,
            cause: Some(Stimulus::Armed),
            repeat_scare,
        }
    }

    #[test]
    fn only_new_scares_cost_reputation() {
        assert_eq!(reputation_delta(&change(AwarenessState::Scared, false)), SCARED_WITNESS_PENALTY);
        assert_eq!(reputation_delta(&change(AwarenessState::Scared, true)), 0.0);
        assert_eq!(reputation_delta(&change(AwarenessState::Suspicious, false)), 0.0);
    }

    #[test]
    fn value_is_clamped_and_classified() {
        let mut rep = Reputation::new(-95.0);
        assert_eq!(rep.apply(-20.0), MIN_REPUTATION);
        assert_eq!(rep.standing(), Standing::Feared);
        assert_eq!(Reputation::new(0.0).standing(), Standing::Neutral);
        assert_eq!(Reputation::new(25.0).standing(), Standing::Liked);
        assert_eq!(Reputation::new(500.0).value(), MAX_REPUTATION);
    }
}
