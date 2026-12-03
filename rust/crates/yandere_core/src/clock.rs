//! Port of `Clock.cs`.
//!
//! The original implementation advanced one second at a time:
//!
//! ```csharp
//! currentSecond += dt;
//! while (currentSecond >= 1f) { IncrementSecond(); currentSecond--; }
//! ```
//!
//! That is correct for normal frame deltas but degenerates when a large `dt`
//! is passed (for example after a loading screen or when the game is
//! unpaused).  This port keeps the same observable state machine while
//! advancing whole seconds in O(1).  `tick_days` also reports how many times
//! the clock wrapped past midnight so `DateAndTime` can advance more than one
//! day.

use serde::{Deserialize, Serialize};

use crate::enums::TimeOfDay;

pub const SECONDS_PER_DAY: i64 = 86_400;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Clock {
    hours: i32,
    minutes: i32,
    seconds: i32,
    current_second: f32,
}

impl Default for Clock {
    fn default() -> Self {
        Self::new(0, 0, 0, 0.0)
    }
}

impl Clock {
    pub const fn new(hours: i32, minutes: i32, seconds: i32, current_second: f32) -> Self {
        Self {
            hours,
            minutes,
            seconds,
            current_second,
        }
    }

    pub const fn from_hms(hours: i32, minutes: i32, seconds: i32) -> Self {
        Self::new(hours, minutes, seconds, 0.0)
    }

    pub fn hours24(&self) -> i32 {
        self.hours
    }

    pub fn hours12(&self) -> i32 {
        let value = self.hours % 12;
        if value != 0 { value } else { 12 }
    }

    pub fn minutes(&self) -> i32 {
        self.minutes
    }

    pub fn seconds(&self) -> i32 {
        self.seconds
    }

    pub fn current_second(&self) -> f32 {
        self.current_second
    }

    pub fn total_seconds(&self) -> i32 {
        self.hours * 3600 + self.minutes * 60 + self.seconds
    }

    pub fn precise_total_seconds(&self) -> f32 {
        self.total_seconds() as f32 + self.current_second
    }

    pub fn is_am(&self) -> bool {
        self.hours < 12
    }

    pub fn time_of_day(&self) -> TimeOfDay {
        match self.hours {
            h if h < 3 => TimeOfDay::Midnight,
            h if h < 6 => TimeOfDay::EarlyMorning,
            h if h < 9 => TimeOfDay::Morning,
            h if h < 12 => TimeOfDay::LateMorning,
            h if h < 15 => TimeOfDay::Noon,
            h if h < 18 => TimeOfDay::Afternoon,
            h if h < 21 => TimeOfDay::Evening,
            _ => TimeOfDay::Night,
        }
    }

    pub fn time_of_day_string(&self) -> &'static str {
        match self.time_of_day() {
            TimeOfDay::Midnight => "Midnight",
            TimeOfDay::EarlyMorning => "Early Morning",
            TimeOfDay::Morning => "Morning",
            TimeOfDay::LateMorning => "Late Morning",
            TimeOfDay::Noon => "Noon",
            TimeOfDay::Afternoon => "Afternoon",
            TimeOfDay::Evening => "Evening",
            TimeOfDay::Night => "Night",
        }
    }

    pub fn is_before(&self, other: &Clock) -> bool {
        self.total_seconds() < other.total_seconds()
    }

    pub fn is_after(&self, other: &Clock) -> bool {
        self.total_seconds() > other.total_seconds()
    }

    pub fn increment_hour(&mut self) {
        self.hours += 1;
        if self.hours == 24 {
            self.hours = 0;
        }
    }

    pub fn increment_minute(&mut self) {
        self.minutes += 1;
        if self.minutes == 60 {
            self.increment_hour();
            self.minutes = 0;
        }
    }

    pub fn increment_second(&mut self) {
        self.seconds += 1;
        if self.seconds == 60 {
            self.increment_minute();
            self.seconds = 0;
        }
    }

    /// Advance whole seconds and return how many midnights were crossed.
    pub fn advance_seconds(&mut self, count: i64) -> u32 {
        if count <= 0 {
            return 0;
        }
        let total = self.total_seconds() as i64 + count;
        let days = (total / SECONDS_PER_DAY) as u32;
        let remainder = total % SECONDS_PER_DAY;
        self.hours = (remainder / 3600) as i32;
        self.minutes = ((remainder % 3600) / 60) as i32;
        self.seconds = (remainder % 60) as i32;
        days
    }

    /// Advance by a frame delta.  Returns the number of day rollovers.
    pub fn tick_days(&mut self, dt: f32) -> u32 {
        if !dt.is_finite() || dt <= 0.0 {
            return 0;
        }
        self.current_second += dt;
        if self.current_second < 1.0 {
            return 0;
        }
        let whole = self.current_second.floor();
        self.current_second -= whole;
        self.advance_seconds(whole as i64)
    }

    /// Faithful `void Tick(float)` API for call sites that do not care about
    /// day rollovers.
    pub fn tick(&mut self, dt: f32) {
        let _ = self.tick_days(dt);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn boundaries_match_the_original() {
        let cases = [
            (0, TimeOfDay::Midnight),
            (2, TimeOfDay::Midnight),
            (3, TimeOfDay::EarlyMorning),
            (5, TimeOfDay::EarlyMorning),
            (6, TimeOfDay::Morning),
            (8, TimeOfDay::Morning),
            (9, TimeOfDay::LateMorning),
            (11, TimeOfDay::LateMorning),
            (12, TimeOfDay::Noon),
            (14, TimeOfDay::Noon),
            (15, TimeOfDay::Afternoon),
            (17, TimeOfDay::Afternoon),
            (18, TimeOfDay::Evening),
            (20, TimeOfDay::Evening),
            (21, TimeOfDay::Night),
            (23, TimeOfDay::Night),
        ];
        for (hour, expected) in cases {
            assert_eq!(Clock::from_hms(hour, 0, 0).time_of_day(), expected);
        }
    }

    #[test]
    fn increments_roll_over() {
        let mut clock = Clock::from_hms(23, 59, 59);
        clock.increment_second();
        assert_eq!(clock, Clock::from_hms(0, 0, 0));
    }

    #[test]
    fn tick_advances_fractional_seconds() {
        let mut clock = Clock::from_hms(7, 0, 0);
        clock.tick(0.4);
        clock.tick(0.7);
        assert_eq!(clock.seconds(), 1);
        assert!((clock.current_second() - 0.1).abs() < 1e-5);
    }

    #[test]
    fn large_dt_advances_many_days_without_looping_per_second() {
        let mut clock = Clock::from_hms(7, 0, 0);
        let days = clock.tick_days(3.0 * SECONDS_PER_DAY as f32 + 3600.0);
        assert_eq!(days, 3);
        assert_eq!(clock, Clock::from_hms(8, 0, 0));
    }

    #[test]
    fn exact_midnight_wrap_is_reported() {
        let mut clock = Clock::from_hms(0, 0, 0);
        assert_eq!(clock.tick_days(SECONDS_PER_DAY as f32), 1);
        assert_eq!(clock, Clock::from_hms(0, 0, 0));
    }
}
