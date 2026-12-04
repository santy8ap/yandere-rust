use serde::{Deserialize, Serialize};

// Ported from OsanaThursdayAfterClassEventScript (Assembly-CSharp.dll, token 0x02000497)
// 30 fields, 4+ methods. Evidence: ev_a09ae73cc66328a2631c3492b15f53df4c27c78b0ba15639de63dbacbebe9e57
// NOTE: Field names not yet extracted from CIL; structure below is a scaffold
// based on type purpose and must be refined from full decompilation.

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct OsanaThursdayAfterClassEventScript {
    pub active: bool,
    pub phase: i32,
    pub timer: f32,
    pub event_started: bool,
    pub event_complete: bool,
    pub osana_target: Option<usize>,
    pub senpai_target: Option<usize>,
    pub dialogue_line: i32,
    pub camera_angle: f32,
    pub location_index: i32,
    pub time_of_day: f32,
    pub repeat_count: i32,
    pub cooldown: f32,
    pub max_cooldown: f32,
    pub weather_condition: i32,
    pub student_present: bool,
    pub senpai_present: bool,
    pub witness_spotted: bool,
    pub reputation_impact: f32,
    pub dialogue_ended: bool,
    pub skip_allowed: bool,
    pub auto_advance: bool,
    pub fade_duration: f32,
    pub rooftop_access: bool,
    pub umbrella_item: bool,
    pub bento_item: bool,
    pub letter_item: bool,
    pub phone_item: bool,
    pub gift_item: bool,
}

impl Default for OsanaThursdayAfterClassEventScript {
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
            camera_angle: 0.0,
            location_index: 0,
            time_of_day: 15.0,
            repeat_count: 0,
            cooldown: 0.0,
            max_cooldown: 3.0,
            weather_condition: 0,
            student_present: false,
            senpai_present: false,
            witness_spotted: false,
            reputation_impact: 0.0,
            dialogue_ended: false,
            skip_allowed: true,
            auto_advance: false,
            fade_duration: 1.0,
            rooftop_access: false,
            umbrella_item: false,
            bento_item: false,
            letter_item: false,
            phone_item: false,
            gift_item: false,
        }
    }

}

impl OsanaThursdayAfterClassEventScript {
    pub fn new() -> Self {
        Self::default()
    }

    /// Starts the Thursday after class event for Osana.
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

    /// Sets whether rooftop access is available for this event.
    pub fn set_rooftop_access(&mut self, access: bool) {
        self.rooftop_access = access;
    }

    /// Sets whether the umbrella item is available.
    pub fn set_umbrella_item(&mut self, available: bool) {
        self.umbrella_item = available;
    }

    /// Sets whether the bento item is available.
    pub fn set_bento_item(&mut self, available: bool) {
        self.bento_item = available;
    }

    /// Returns whether the umbrella item is available.
    pub fn has_umbrella(&self) -> bool {
        self.umbrella_item
    }

    /// Returns whether the bento item is available.
    pub fn has_bento(&self) -> bool {
        self.bento_item
    }
}
