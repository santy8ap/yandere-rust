//! Engine-independent port of `SchemeManagerScript.cs`.
//!
//! The manager owns the 1000-entry stage/unlock arrays used by Info-chan's
//! schemes, applies the daily expulsion/rejection unlocks, advances or fails
//! schemes from the clock, and persists everything through `SchemeGlobals`.
//! Unity prompts, notifications and `SchemesScript` UI calls are reduced to
//! flags in [`SchemeUpdate`].

use serde::{Deserialize, Serialize};

use crate::date_and_time::DayOfWeek;
use crate::globals::{date_globals, scheme_globals};

/// `SchemeManagerScript` uses arrays indexed `1..1000` (index 0 is unused).
pub const SCHEME_ARRAY_LEN: usize = 1001;

/// Text shown by the original when a timed scheme runs out.
pub const SCHEME_FAILED_TEXT: &str = "Scheme failed! You were too slow.";

/// The inputs and world state read by `SchemeManagerScript.Update`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SchemeUpdateContext {
    pub hour_time: f32,
    pub week: i32,
    pub reputation_plus_pending: f32,
    pub next_step_input_active: bool,
    pub xbox_a_held: bool,
    pub lb_pressed: bool,
    pub rb_pressed: bool,
    pub delta_time: f32,
}

impl Default for SchemeUpdateContext {
    fn default() -> Self {
        Self {
            hour_time: 0.0,
            week: 1,
            reputation_plus_pending: 0.0,
            next_step_input_active: false,
            xbox_a_held: false,
            lb_pressed: false,
            rb_pressed: false,
            delta_time: 0.0,
        }
    }
}

/// What the UI layer should react to after [`SchemeManager::update`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SchemeUpdate {
    /// `Schemes.UpdateInstructions()` was called.
    pub instructions_changed: bool,
    /// The custom "Scheme failed!" notification should be shown.
    pub failed: bool,
}

/// Port of `SchemeManagerScript`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SchemeManager {
    /// `SchemeID`: the scheme whose stage the debug LB/RB keys change.
    pub scheme_id: i32,
    /// `CurrentCategory`.
    pub current_category: i32,
    /// `CurrentScheme`.
    pub current_scheme: i32,
    /// `ClockCheck`.
    pub clock_check: bool,
    /// `Timer`.
    pub timer: f32,
    /// `SchemeUnlocked[1..1000]`.
    pub scheme_unlocked: Vec<bool>,
    /// `SchemePreviousStage[1..1000]`.
    pub scheme_previous_stage: Vec<i32>,
    /// `SchemeStage[1..1000]`.
    pub scheme_stage: Vec<i32>,
    /// `CurrentSteps` (the instructions string is owned by `SchemesScript`).
    pub current_steps: String,
    /// `Initialized`.
    pub initialized: bool,
    /// `enabled` from the `MonoBehaviour`; failures disable the manager.
    pub enabled: bool,
}

impl Default for SchemeManager {
    fn default() -> Self {
        Self {
            scheme_id: 0,
            current_category: 0,
            current_scheme: 0,
            clock_check: false,
            timer: 0.0,
            scheme_unlocked: vec![false; SCHEME_ARRAY_LEN],
            scheme_previous_stage: vec![0; SCHEME_ARRAY_LEN],
            scheme_stage: vec![0; SCHEME_ARRAY_LEN],
            current_steps: String::new(),
            initialized: false,
            enabled: true,
        }
    }
}

impl SchemeManager {
    pub fn new() -> Self {
        Self::default()
    }

    /// `SchemeManagerScript.Start`.
    pub fn start(&mut self) {
        if !self.initialized {
            for id in 1..SCHEME_ARRAY_LEN {
                self.scheme_unlocked[id] = scheme_globals::get_scheme_unlocked(id as i32);
            }
            self.initialized = true;
        }

        if scheme_globals::unlock_expulsion_daily() {
            match date_globals::weekday() {
                DayOfWeek::Tuesday => self.current_scheme = 2,
                DayOfWeek::Wednesday => self.current_scheme = 3,
                DayOfWeek::Thursday => self.current_scheme = 4,
                DayOfWeek::Friday => self.current_scheme = 5,
                _ => {}
            }
        }
        if scheme_globals::unlock_rejection_daily() {
            match date_globals::weekday() {
                DayOfWeek::Tuesday => self.current_scheme = 22,
                DayOfWeek::Wednesday => self.current_scheme = 23,
                DayOfWeek::Thursday => self.current_scheme = 24,
                DayOfWeek::Friday => self.current_scheme = 25,
                _ => {}
            }
        }
        if scheme_globals::unlock_expulsion_daily() || scheme_globals::unlock_rejection_daily() {
            self.set_scheme_stage(self.current_scheme, 1);
        }
    }

    /// `SchemeManagerScript.Update`.
    pub fn update(&mut self, ctx: SchemeUpdateContext) -> SchemeUpdate {
        let mut result = SchemeUpdate::default();
        // A failed scheme disables the MonoBehaviour, so Unity stops calling
        // Update from that frame onwards.
        if !self.enabled {
            return result;
        }

        if self.current_category > 3
            && self.current_scheme > 5
            && self.current_scheme < 11
            && ctx.hour_time > 15.5
        {
            self.fail_scheme(&mut result);
        } else if ctx.week == 1
            && self.current_category > 3
            && self.current_scheme == 11
            && self.get_scheme_stage(self.scheme_id) == 1
        {
            if ctx.hour_time > 8.5 {
                self.fail_scheme(&mut result);
            } else if ctx.reputation_plus_pending >= 10.0 {
                self.set_scheme_stage(self.scheme_id, self.get_scheme_stage(self.scheme_id) + 1);
                result.instructions_changed = true;
            }
        }

        if ctx.next_step_input_active && ctx.xbox_a_held {
            if ctx.lb_pressed {
                let stage = self.get_scheme_stage(self.scheme_id) - 1;
                self.set_scheme_stage(self.scheme_id, stage);
                result.instructions_changed = true;
            } else if ctx.rb_pressed {
                let stage = self.get_scheme_stage(self.scheme_id) + 1;
                self.set_scheme_stage(self.scheme_id, stage);
                result.instructions_changed = true;
            }
        }

        // `!(HourTime > 8.25f)` also returns for NaN.
        if !self.clock_check || !(ctx.hour_time > 8.25) {
            return result;
        }
        self.timer += ctx.delta_time;
        if self.timer > 1.0 {
            self.timer = 0.0;
            if self.get_scheme_stage(410) == 1 {
                self.set_scheme_stage(410, 2);
                result.instructions_changed = true;
                self.clock_check = false;
            }
        }
        result
    }

    fn fail_scheme(&mut self, result: &mut SchemeUpdate) {
        self.set_scheme_stage(self.scheme_id, 100);
        result.failed = true;
        result.instructions_changed = true;
        self.enabled = false;
    }

    /// `SetSchemeStage`.
    pub fn set_scheme_stage(&mut self, scheme: i32, stage: i32) {
        if let Some(slot) = self.scheme_stage.get_mut(scheme as usize) {
            *slot = stage;
        }
    }

    /// `GetSchemeStage`.
    pub fn get_scheme_stage(&self, scheme: i32) -> i32 {
        self.scheme_stage.get(scheme as usize).copied().unwrap_or(0)
    }

    /// `SaveSchemeData`: write the current arrays back to `SchemeGlobals`.
    pub fn save_scheme_data(&self) {
        scheme_globals::set_current_scheme(self.current_scheme);
        for id in 1..SCHEME_ARRAY_LEN {
            let key = id as i32;
            scheme_globals::set_scheme_previous_stage(key, self.scheme_previous_stage[id]);
            scheme_globals::set_scheme_unlocked(key, self.scheme_unlocked[id]);
            scheme_globals::set_scheme_stage(key, self.scheme_stage[id]);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::globals::game_globals;
    use crate::prefs;

    fn fresh() -> SchemeManager {
        prefs::reset();
        game_globals::set_profile(1);
        SchemeManager::new()
    }

    #[test]
    fn start_loads_unlocks_and_applies_the_daily_schemes() {
        let mut manager = fresh();
        scheme_globals::set_scheme_unlocked(5, true);
        scheme_globals::set_unlock_expulsion_daily(true);
        date_globals::set_weekday(DayOfWeek::Tuesday);

        manager.start();
        assert!(manager.initialized);
        assert!(manager.scheme_unlocked[5]);
        assert_eq!(manager.current_scheme, 2);
        assert_eq!(manager.get_scheme_stage(2), 1);

        // The rejection unlock runs after the expulsion unlock and wins.
        let mut manager = fresh();
        scheme_globals::set_unlock_rejection_daily(true);
        date_globals::set_weekday(DayOfWeek::Thursday);
        manager.start();
        assert_eq!(manager.current_scheme, 24);
        assert_eq!(manager.get_scheme_stage(24), 1);
    }

    #[test]
    fn timed_osana_scheme_fails_after_1530() {
        let mut manager = fresh();
        manager.current_category = 4;
        manager.current_scheme = 6;
        manager.scheme_id = 410;

        let result = manager.update(SchemeUpdateContext {
            hour_time: 15.6,
            ..Default::default()
        });

        assert!(result.failed);
        assert!(result.instructions_changed);
        assert!(!manager.enabled);
        assert_eq!(manager.get_scheme_stage(410), 100);
    }

    #[test]
    fn reputation_advances_scheme_11_before_830() {
        let mut manager = fresh();
        manager.current_category = 4;
        manager.current_scheme = 11;
        manager.scheme_id = 410;
        manager.set_scheme_stage(410, 1);

        let result = manager.update(SchemeUpdateContext {
            hour_time: 8.0,
            week: 1,
            reputation_plus_pending: 10.0,
            ..Default::default()
        });
        assert!(!result.failed);
        assert!(result.instructions_changed);
        assert_eq!(manager.get_scheme_stage(410), 2);

        let mut manager = fresh();
        manager.current_category = 4;
        manager.current_scheme = 11;
        manager.scheme_id = 410;
        manager.set_scheme_stage(410, 1);
        let result = manager.update(SchemeUpdateContext {
            hour_time: 8.6,
            week: 1,
            ..Default::default()
        });
        assert!(result.failed);
        assert_eq!(manager.get_scheme_stage(410), 100);
    }

    #[test]
    fn debug_buttons_adjust_the_selected_stage() {
        let mut manager = fresh();
        manager.scheme_id = 410;
        manager.set_scheme_stage(410, 3);

        manager.update(SchemeUpdateContext {
            next_step_input_active: true,
            xbox_a_held: true,
            lb_pressed: true,
            ..Default::default()
        });
        assert_eq!(manager.get_scheme_stage(410), 2);

        manager.update(SchemeUpdateContext {
            next_step_input_active: true,
            xbox_a_held: true,
            rb_pressed: true,
            ..Default::default()
        });
        assert_eq!(manager.get_scheme_stage(410), 3);
    }

    #[test]
    fn clock_check_advances_scheme_410_after_825() {
        let mut manager = fresh();
        manager.clock_check = true;
        manager.set_scheme_stage(410, 1);

        let result = manager.update(SchemeUpdateContext {
            hour_time: 8.3,
            delta_time: 1.1,
            ..Default::default()
        });
        assert!(result.instructions_changed);
        assert_eq!(manager.get_scheme_stage(410), 2);
        assert!(!manager.clock_check);
        assert_eq!(manager.timer, 0.0);
    }

    #[test]
    fn save_scheme_data_writes_every_global() {
        let mut manager = fresh();
        manager.current_scheme = 7;
        manager.scheme_previous_stage[7] = 3;
        manager.scheme_unlocked[7] = true;
        manager.scheme_stage[7] = 4;
        manager.save_scheme_data();

        assert_eq!(scheme_globals::current_scheme(), 7);
        assert_eq!(scheme_globals::get_scheme_previous_stage(7), 3);
        assert!(scheme_globals::get_scheme_unlocked(7));
        assert_eq!(scheme_globals::get_scheme_stage(7), 4);
    }
}
