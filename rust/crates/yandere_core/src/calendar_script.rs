use serde::{Deserialize, Serialize};

// Ported from CalendarScript (Assembly-CSharp.dll, token 0x0200013c)
// 67 fields, 18 methods. Evidence: ev_fbdfb0999197d2df11ba54eeea0f04e9ef4dce55ea5ffa0b83f27b5a08b098f9
// School calendar system: date/time, challenge windows, grayscale/vignette effects.

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CalendarScript {
    pub new_title_screen_profile: Option<()>,
    pub grayscale_effect: Option<()>,
    pub input_device: Option<()>,
    pub challenge: Option<()>,
    pub vignette: Option<()>,
    pub json: Option<()>,
    pub skip_confirmation_window: Option<()>,
    pub congratulations_window: Option<()>,
    pub reset_week_error_window: Option<()>,
    pub confirmation_window: Option<()>,
    pub reset_week_window: Option<()>,
    pub club_kick_window: Option<()>,
    pub game_over_window: Option<()>,
    pub amai_window: Option<()>,
    pub fun_girl: Option<()>,
    pub deadline_label: Option<()>,
    pub reset_button: Option<()>,
    pub active: bool,
    pub day: i32,
    pub week: i32,
    pub period: i32,
    pub time: f32,
    pub deadline: f32,
    pub challenge_active: bool,
    pub reset_confirmed: bool,
}

impl Default for CalendarScript {
    fn default() -> Self {
        Self {
            new_title_screen_profile: None,
            grayscale_effect: None,
            input_device: None,
            challenge: None,
            vignette: None,
            json: None,
            skip_confirmation_window: None,
            congratulations_window: None,
            reset_week_error_window: None,
            confirmation_window: None,
            reset_week_window: None,
            club_kick_window: None,
            game_over_window: None,
            amai_window: None,
            fun_girl: None,
            deadline_label: None,
            reset_button: None,
            active: true,
            day: 1,
            week: 1,
            period: 0,
            time: 0.0,
            deadline: 0.0,
            challenge_active: false,
            reset_confirmed: false,
        }
    }
}

impl CalendarScript {
    pub fn new() -> Self {
        Self::default()
    }

    /// Advances the calendar by one period (e.g., morning -> lunch -> afternoon).
    pub fn advance_period(&mut self) {
        self.period += 1;
        if self.period >= 3 {
            self.period = 0;
            self.advance_day();
        }
    }

    /// Advances to the next day.
    pub fn advance_day(&mut self) {
        self.day += 1;
        if self.day > 5 {
            self.day = 1;
            self.week += 1;
        }
        self.time = 0.0;
    }

    /// Sets the current time of day (0.0 to 1.0).
    pub fn set_time(&mut self, time: f32) {
        self.time = time.clamp(0.0, 1.0);
    }

    /// Returns whether the challenge is active.
    pub fn is_challenge_active(&self) -> bool {
        self.challenge_active
    }

    /// Returns the current day of the week (1-5).
    pub fn get_day(&self) -> i32 {
        self.day
    }

    /// Returns the current week number.
    pub fn get_week(&self) -> i32 {
        self.week
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn calendar_default_values() {
        let cal = CalendarScript::new();
        assert_eq!(cal.day, 1);
        assert_eq!(cal.week, 1);
        assert_eq!(cal.period, 0);
        assert!(cal.active);
    }

    #[test]
    fn calendar_advance_period_rolls_over_day() {
        let mut cal = CalendarScript::new();
        cal.advance_period();
        cal.advance_period();
        cal.advance_period(); // Should roll over to next day
        assert_eq!(cal.day, 2);
        assert_eq!(cal.period, 0);
    }

    #[test]
    fn calendar_advance_day_rolls_over_week() {
        let mut cal = CalendarScript::new();
        for _ in 0..5 {
            cal.advance_day();
        }
        assert_eq!(cal.day, 1);
        assert_eq!(cal.week, 2);
    }

    #[test]
    fn calendar_clamp_time() {
        let mut cal = CalendarScript::new();
        cal.set_time(-0.5);
        assert_eq!(cal.time, 0.0);
        cal.set_time(1.5);
        assert_eq!(cal.time, 1.0);
    }
}