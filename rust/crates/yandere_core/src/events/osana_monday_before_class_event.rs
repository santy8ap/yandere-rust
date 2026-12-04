use serde::{Deserialize, Serialize};

// Ported from OsanaMondayBeforeClassEventScript (Assembly-CSharp.dll, token 0x02000494)
// 24 fields, 5 methods. Evidence: ev_a09ae73cc66328a2631c3492b15f53df4c27c78b0ba15639de63dbacbebe9e57
// NOTE: Field names not yet extracted from CIL; structure below is a scaffold
// based on type purpose and must be refined from full decompilation.

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct OsanaMondayBeforeClassEventScript {
    pub active: bool,
    pub phase: i32,
    pub timer: f32,
    pub event_started: bool,
    pub event_complete: bool,
    pub osana_target: Option<usize>,
    pub senpai_target: Option<usize>,
    pub dialogue_line: i32,
    pub camera_zoom: f32,
    pub repeat_count: i32,
    pub cooldown: f32,
    pub max_cooldown: f32,
    pub location_index: i32,
    pub time_of_day: f32,
    pub weather_condition: i32,
    pub student_present: bool,
    pub senpai_present: bool,
    pub witness_spotted: bool,
    pub reputation_impact: f32,
    pub dialogue_ended: bool,
    pub skip_allowed: bool,
    pub auto_advance: bool,
    pub fade_duration: f32,
}

impl Default for OsanaMondayBeforeClassEventScript {
    fn default() -> Self {
        Self {
            active: false,
            phase: 0,
            timer: 0.0,
            event_started: false,
            event_complete: false,
            osana_target: None,
            senpai_target: None,
            dialogue_line: 0,
            camera_zoom: 1.0,
            repeat_count: 0,
            cooldown: 0.0,
            max_cooldown: 3.0,
            location_index: 0,
            time_of_day: 8.0,
            weather_condition: 0,
            student_present: false,
            senpai_present: false,
            witness_spotted: false,
            reputation_impact: 0.0,
            dialogue_ended: false,
            skip_allowed: true,
            auto_advance: false,
            fade_duration: 1.0,
        }
    }
}

impl OsanaMondayBeforeClassEventScript {
    pub fn new() -> Self {
        Self::default()
    }

    /// Starts the Monday before class event for Osana.
    pub fn start_event(&mut self, osana: usize, senpai: usize) {
        self.active = true;
        self.event_started = true;
        self.event_complete = false;
        self.osana_target = Some(osana);
        self.senpai_target = Some(senpai);
        self.phase = 0;
        self.timer = 0.0;
        self.dialogue_line = 0;
        self.reputation_impact = 0.0;
    }

    /// Updates the event each frame.
    pub fn update(&mut self, delta: f32) {
        if !self.active || self.event_complete {
            return;
        }
        self.timer += delta;
        if self.cooldown > 0.0 {
            self.cooldown = (self.cooldown - delta).max(0.0);
        }
    }

    /// Advances to the next dialogue line.
    pub fn advance_dialogue(&mut self) {
        self.dialogue_line += 1;
        self.timer = 0.0;
    }

    /// Completes the event.
    pub fn complete_event(&mut self) {
        self.event_complete = true;
        self.active = false;
    }

    /// Returns whether the event is complete.
    pub fn is_complete(&self) -> bool {
        self.event_complete
    }

    /// Returns whether Osana is present in the event.
    pub fn is_osana_present(&self) -> bool {
        self.student_present
    }

    /// Returns whether Senpai is present in the event.
    pub fn is_senpai_present(&self) -> bool {
        self.senpai_present
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn osana_monday_default_inactive() {
        let event = OsanaMondayBeforeClassEventScript::new();
        assert!(!event.active);
        assert!(!event.event_started);
        assert!(!event.is_complete());
    }

    #[test]
    fn osana_monday_start_event() {
        let mut event = OsanaMondayBeforeClassEventScript::new();
        event.start_event(1, 2);
        assert!(event.active);
        assert!(event.event_started);
        assert_eq!(event.osana_target, Some(1));
        assert_eq!(event.senpai_target, Some(2));
        assert_eq!(event.phase, 0);
    }

    #[test]
    fn osana_monday_complete_event() {
        let mut event = OsanaMondayBeforeClassEventScript::new();
        event.start_event(1, 2);
        event.complete_event();
        assert!(event.is_complete());
        assert!(!event.active);
    }

    #[test]
    fn osana_monday_advance_dialogue() {
        let mut event = OsanaMondayBeforeClassEventScript::new();
        event.start_event(1, 2);
        event.advance_dialogue();
        assert_eq!(event.dialogue_line, 1);
    }

    #[test]
    fn osana_monday_cooldown_decreases() {
        let mut event = OsanaMondayBeforeClassEventScript::new();
        event.start_event(1, 2);
        event.cooldown = 2.0;
        event.update(1.0);
        assert!((event.cooldown - 1.0).abs() < f32::EPSILON);
    }
}