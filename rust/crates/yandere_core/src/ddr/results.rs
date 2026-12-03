//! Transition from a finished song through the results screen and back to the campus.

use super::{level_select::LevelSelector, playback::SongEnd, realtime_wait::RealtimeWait};
use crate::{globals::game_globals, prefs};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ContinueInput {
    /// A new press on this frame, as reported by Unity's Input.anyKeyDown.
    pub any_key_down: bool,
    /// Current held state of the left, right, and middle mouse buttons.
    pub mouse_held: [bool; 3],
}

/// One-shot requests. Start the text fade before returning to the campus if both are set.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ResultsActions {
    pub fade_continue: bool,
    pub boot_out: bool,
}

#[derive(Debug)]
enum Phase {
    Waiting(RealtimeWait),
    AcceptingInput,
    Closed,
}

#[derive(Debug)]
pub struct ResultsScreen {
    outcome: SongEnd,
    phase: Phase,
}

impl SongEnd {
    /// Enter results on the final playback frame. Use stable asset identities for both
    /// levels. The excluded identity belongs to the fifth entry of the manager's catalog.
    /// The caller stops audio, starts the gameplay UI fade-out, and presents the outcome.
    /// Call on the thread that owns the active profile and preferences.
    pub fn into_results<Id: Eq>(
        self,
        loaded_level: &mut Option<Id>,
        excluded_level: &Id,
        selector: &mut LevelSelector,
    ) -> ResultsScreen {
        if matches!(self, SongEnd::Complete(_))
            && loaded_level.as_ref() != Some(excluded_level)
            && !game_globals::debug()
        {
            prefs::set_int("Dance", 1);
            prefs::set_int("a", 1);
        }
        *loaded_level = None;
        selector.close();
        ResultsScreen {
            outcome: self,
            phase: Phase::Waiting(RealtimeWait::new(2.0)),
        }
    }
}

impl ResultsScreen {
    pub fn outcome(&self) -> &SongEnd {
        &self.outcome
    }

    /// Poll once per frame with monotonic, unscaled seconds and the current input.
    /// Input on the frame the wait expires is eligible immediately.
    pub fn poll(&mut self, realtime: impl FnMut() -> f32, input: ContinueInput) -> ResultsActions {
        let mut actions = ResultsActions::default();
        match &mut self.phase {
            Phase::Waiting(wait) => {
                if !wait.elapsed(realtime) {
                    return actions;
                }
                actions.fade_continue = true;
                self.phase = Phase::AcceptingInput;
            }
            Phase::AcceptingInput => {}
            Phase::Closed => return actions,
        }
        if input.any_key_down && !input.mouse_held.contains(&true) {
            self.phase = Phase::Closed;
            actions.boot_out = true;
        }
        actions
    }
}
