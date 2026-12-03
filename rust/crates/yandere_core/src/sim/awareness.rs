//! What one NPC thinks of the player right now, as a small state machine.
//!
//! ```text
//!            suspicion meter fills           meter drains to 0
//!   Calm ─────────────────────────▶ Suspicious ──────────────▶ Calm
//!     │                               ▲    │
//!     │ sees danger                   │    │ sees danger
//!     ▼                               │    ▼
//!   Scared ───────────────────────────┘  Scared
//!            scare timer runs out
//! ```
//!
//! Suspicious conduct fills a meter instead of flipping the state at once,
//! so running past the edge of someone's vision is forgiven and sprinting
//! right in front of them is not.  Danger skips the meter.

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum AwarenessState {
    #[default]
    Calm,
    Suspicious,
    Scared,
}

/// Something about the player that an NPC can notice.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Stimulus {
    Running,
    CarryingItem,
    Armed,
}

impl Stimulus {
    /// Dangerous stimuli scare an NPC immediately.
    pub fn is_dangerous(self) -> bool {
        matches!(self, Self::Armed)
    }

    /// How fast a suspicious stimulus fills the meter, relative to
    /// [`AwarenessTuning::fill_per_sec`].
    pub fn weight(self) -> f32 {
        match self {
            Self::Running => 0.6,
            Self::CarryingItem | Self::Armed => 1.0,
        }
    }
}

/// What the player is doing this frame, as seen from outside.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Conduct {
    pub running: bool,
    pub carrying_item: bool,
    pub armed: bool,
}

impl Conduct {
    /// The single most alarming thing about the player, if any.  NPCs react
    /// to the worst thing they see, not to the sum.
    pub fn most_alarming(&self) -> Option<Stimulus> {
        if self.armed {
            Some(Stimulus::Armed)
        } else if self.carrying_item {
            Some(Stimulus::CarryingItem)
        } else if self.running {
            Some(Stimulus::Running)
        } else {
            None
        }
    }
}

/// One NPC seeing a stimulus this frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sighting {
    pub stimulus: Stimulus,
    /// How clearly it is seen, `0..=1`: 1 is right in front, 0 is at the
    /// edge of vision.
    pub intensity: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct AwarenessTuning {
    /// Meter filled per second by a weight-1 stimulus at intensity 1.
    pub fill_per_sec: f32,
    /// Meter drained per second while nothing suspicious is in view.
    pub drain_per_sec: f32,
    /// How long a scare lasts once the danger is out of view.
    pub scared_secs: f32,
}

impl Default for AwarenessTuning {
    fn default() -> Self {
        Self {
            fill_per_sec: 0.8,
            drain_per_sec: 0.15,
            scared_secs: 8.0,
        }
    }
}

/// A state transition reported by [`Awareness::update`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AwarenessChange {
    pub from: AwarenessState,
    pub to: AwarenessState,
    /// What was seen this frame; `None` when the NPC calmed down.
    pub cause: Option<Stimulus>,
    /// True when this NPC has been scared before since the last
    /// [`Awareness::start_new_day`]: the same witness seeing the same thing
    /// again is not news.
    pub repeat_scare: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Awareness {
    state: AwarenessState,
    /// `0..=1`; reaching 1 makes a calm NPC suspicious.
    suspicion: f32,
    /// Seconds left while scared.
    scared_left: f32,
    /// Has seen danger today.
    witnessed_danger: bool,
}

impl Awareness {
    pub fn state(&self) -> AwarenessState {
        self.state
    }

    /// Meter level, for a HUD indicator.
    pub fn suspicion(&self) -> f32 {
        self.suspicion
    }

    pub fn witnessed_danger(&self) -> bool {
        self.witnessed_danger
    }

    /// Forget yesterday.  Call when a new day starts.
    pub fn start_new_day(&mut self) {
        *self = Self::default();
    }

    /// Advance by `dt` seconds.  Returns the transition if the state changed.
    pub fn update(
        &mut self,
        sighting: Option<Sighting>,
        dt: f32,
        tuning: &AwarenessTuning,
    ) -> Option<AwarenessChange> {
        let from = self.state;
        let repeat_scare = self.witnessed_danger;

        match sighting {
            Some(seen) if seen.stimulus.is_dangerous() => self.scare(tuning),
            _ if self.state == AwarenessState::Scared => self.recover_from_scare(dt),
            Some(seen) => self.notice(seen, dt, tuning),
            None => self.cool_down(dt, tuning),
        }

        (self.state != from).then_some(AwarenessChange {
            from,
            to: self.state,
            cause: sighting.map(|seen| seen.stimulus),
            repeat_scare: self.state == AwarenessState::Scared && repeat_scare,
        })
    }

    /// Entering or staying scared: the timer restarts while danger is seen.
    fn scare(&mut self, tuning: &AwarenessTuning) {
        self.state = AwarenessState::Scared;
        self.suspicion = 1.0;
        self.scared_left = tuning.scared_secs;
        self.witnessed_danger = true;
    }

    /// A scared NPC ignores mere suspicious conduct; once the timer runs out
    /// it stays wary (meter full) instead of going straight back to calm.
    fn recover_from_scare(&mut self, dt: f32) {
        self.scared_left -= dt;
        if self.scared_left <= 0.0 {
            self.scared_left = 0.0;
            self.state = AwarenessState::Suspicious;
        }
    }

    fn notice(&mut self, seen: Sighting, dt: f32, tuning: &AwarenessTuning) {
        let rate = tuning.fill_per_sec * seen.stimulus.weight() * seen.intensity.clamp(0.0, 1.0);
        self.suspicion = (self.suspicion + rate * dt).min(1.0);
        if self.suspicion >= 1.0 {
            self.state = AwarenessState::Suspicious;
        }
    }

    fn cool_down(&mut self, dt: f32, tuning: &AwarenessTuning) {
        self.suspicion = (self.suspicion - tuning.drain_per_sec * dt).max(0.0);
        if self.suspicion <= 0.0 {
            self.state = AwarenessState::Calm;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TUNING: AwarenessTuning = AwarenessTuning {
        fill_per_sec: 1.0,
        drain_per_sec: 0.5,
        scared_secs: 2.0,
    };

    fn seen(stimulus: Stimulus, intensity: f32) -> Option<Sighting> {
        Some(Sighting {
            stimulus,
            intensity,
        })
    }

    /// Runs `update` in 0.1 s steps and collects the transitions.
    fn run(
        awareness: &mut Awareness,
        sighting: Option<Sighting>,
        secs: f32,
    ) -> Vec<AwarenessChange> {
        let steps = (secs / 0.1).round() as usize;
        (0..steps)
            .filter_map(|_| awareness.update(sighting, 0.1, &TUNING))
            .collect()
    }

    #[test]
    fn suspicion_builds_up_before_the_state_changes() {
        let mut npc = Awareness::default();
        assert!(run(&mut npc, seen(Stimulus::CarryingItem, 1.0), 0.5).is_empty());
        assert_eq!(npc.state(), AwarenessState::Calm);

        let changes = run(&mut npc, seen(Stimulus::CarryingItem, 1.0), 0.6);
        assert_eq!(changes.len(), 1);
        assert_eq!(changes[0].to, AwarenessState::Suspicious);
        assert_eq!(changes[0].cause, Some(Stimulus::CarryingItem));
    }

    #[test]
    fn faint_sightings_fill_slower_and_zero_never_does() {
        let mut far = Awareness::default();
        run(&mut far, seen(Stimulus::Running, 0.0), 10.0);
        assert_eq!(far.state(), AwarenessState::Calm);
        assert_eq!(far.suspicion(), 0.0);

        let mut near = Awareness::default();
        run(&mut near, seen(Stimulus::Running, 1.0), 1.0);
        assert!(near.suspicion() > 0.5 && near.suspicion() < 0.7);
    }

    #[test]
    fn suspicion_drains_back_to_calm() {
        let mut npc = Awareness::default();
        run(&mut npc, seen(Stimulus::CarryingItem, 1.0), 1.0);
        assert_eq!(npc.state(), AwarenessState::Suspicious);

        let changes = run(&mut npc, None, 2.1);
        assert_eq!(changes.len(), 1);
        assert_eq!(changes[0].to, AwarenessState::Calm);
        assert_eq!(changes[0].cause, None);
    }

    #[test]
    fn danger_scares_at_once_then_wears_off() {
        let mut npc = Awareness::default();
        let change = npc.update(seen(Stimulus::Armed, 0.1), 0.1, &TUNING).unwrap();
        assert_eq!((change.from, change.to), (AwarenessState::Calm, AwarenessState::Scared));
        assert!(!change.repeat_scare);

        // Mere suspicious conduct doesn't end or extend the scare.
        let changes = run(&mut npc, seen(Stimulus::Running, 1.0), 2.0);
        assert_eq!(changes.len(), 1);
        assert_eq!(changes[0].to, AwarenessState::Suspicious);
    }

    #[test]
    fn danger_in_view_keeps_the_npc_scared_without_new_transitions() {
        let mut npc = Awareness::default();
        let changes = run(&mut npc, seen(Stimulus::Armed, 1.0), 10.0);
        assert_eq!(changes.len(), 1);
        assert_eq!(npc.state(), AwarenessState::Scared);
    }

    #[test]
    fn second_scare_is_flagged_as_repeat_until_a_new_day() {
        let mut npc = Awareness::default();
        run(&mut npc, seen(Stimulus::Armed, 1.0), 0.1);
        run(&mut npc, None, 2.0); // scare wears off → Suspicious

        let again = npc.update(seen(Stimulus::Armed, 1.0), 0.1, &TUNING).unwrap();
        assert!(again.repeat_scare);

        npc.start_new_day();
        let fresh = npc.update(seen(Stimulus::Armed, 1.0), 0.1, &TUNING).unwrap();
        assert!(!fresh.repeat_scare);
    }

    #[test]
    fn conduct_reports_the_worst_stimulus() {
        let conduct = Conduct {
            running: true,
            carrying_item: true,
            armed: false,
        };
        assert_eq!(conduct.most_alarming(), Some(Stimulus::CarryingItem));
        assert_eq!(Conduct::default().most_alarming(), None);
    }
}
