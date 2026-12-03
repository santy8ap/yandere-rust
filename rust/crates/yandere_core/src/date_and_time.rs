//! Port of `DateAndTime.cs` with the original multi-day rollover bug fixed.
//!
//! Original `Tick` compared the hour before and after ticking the clock and
//! advanced at most one weekday.  That misses exact 24-hour deltas (the hour
//! is equal) and any delta longer than a day.  `Clock::tick_days` reports the
//! real number of midnights crossed, so this port advances every one of them.

use serde::{Deserialize, Serialize};

use crate::clock::Clock;
use crate::enums::EnumInt;

/// `System.DayOfWeek`: Sunday = 0 ... Saturday = 6.
#[repr(i32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum DayOfWeek {
    Sunday = 0,
    Monday = 1,
    Tuesday = 2,
    Wednesday = 3,
    Thursday = 4,
    Friday = 5,
    Saturday = 6,
}

impl DayOfWeek {
    pub fn next(self) -> Self {
        match self {
            Self::Sunday => Self::Monday,
            Self::Monday => Self::Tuesday,
            Self::Tuesday => Self::Wednesday,
            Self::Wednesday => Self::Thursday,
            Self::Thursday => Self::Friday,
            Self::Friday => Self::Saturday,
            Self::Saturday => Self::Sunday,
        }
    }
}

impl EnumInt for DayOfWeek {
    fn from_i32(value: i32) -> Option<Self> {
        match value {
            0 => Some(Self::Sunday),
            1 => Some(Self::Monday),
            2 => Some(Self::Tuesday),
            3 => Some(Self::Wednesday),
            4 => Some(Self::Thursday),
            5 => Some(Self::Friday),
            6 => Some(Self::Saturday),
            _ => None,
        }
    }

    fn as_i32(self) -> i32 {
        self as i32
    }
}

impl Default for DayOfWeek {
    fn default() -> Self {
        Self::Sunday
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct DateAndTime {
    week: i32,
    weekday: DayOfWeek,
    clock: Clock,
}

impl DateAndTime {
    pub fn new(week: i32, weekday: DayOfWeek, clock: Clock) -> Self {
        Self {
            week,
            weekday,
            clock,
        }
    }

    pub fn week(&self) -> i32 {
        self.week
    }

    pub fn weekday(&self) -> DayOfWeek {
        self.weekday
    }

    pub fn clock(&self) -> &Clock {
        &self.clock
    }

    pub fn clock_mut(&mut self) -> &mut Clock {
        &mut self.clock
    }

    pub fn total_seconds(&self) -> i32 {
        self.week * 604_800 + self.weekday.as_i32() * 86_400 + self.clock.total_seconds()
    }

    pub fn increment_week(&mut self) {
        self.week += 1;
    }

    pub fn increment_weekday(&mut self) {
        let mut value = self.weekday.as_i32();
        value += 1;
        if value == 7 {
            self.increment_week();
            value = 0;
        }
        self.weekday = DayOfWeek::from_i32(value).expect("weekday in 0..=6");
    }

    /// Advance time and every crossed day.  Returns the number of days crossed.
    pub fn tick(&mut self, dt: f32) -> u32 {
        let days = self.clock.tick_days(dt);
        for _ in 0..days {
            self.increment_weekday();
        }
        days
    }
}

impl Default for DateAndTime {
    fn default() -> Self {
        Self::new(1, DayOfWeek::Monday, Clock::default())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::clock::SECONDS_PER_DAY;

    #[test]
    fn one_day_rolls_to_next_weekday() {
        let mut date = DateAndTime::new(1, DayOfWeek::Monday, Clock::from_hms(7, 0, 0));
        date.tick(17.0 * 3600.0);
        assert_eq!(date.weekday(), DayOfWeek::Tuesday);
        assert_eq!(date.clock().hours24(), 0);
    }

    #[test]
    fn exact_24_hours_advances_one_day() {
        let mut date = DateAndTime::new(1, DayOfWeek::Monday, Clock::from_hms(0, 0, 0));
        assert_eq!(date.tick(SECONDS_PER_DAY as f32), 1);
        assert_eq!(date.weekday(), DayOfWeek::Tuesday);
        assert_eq!(date.clock(), &Clock::from_hms(0, 0, 0));
    }

    #[test]
    fn multi_day_delta_advances_each_day_and_week() {
        let mut date = DateAndTime::new(1, DayOfWeek::Saturday, Clock::from_hms(12, 0, 0));
        assert_eq!(date.tick(2.5 * SECONDS_PER_DAY as f32), 3);
        assert_eq!(date.week(), 2);
        assert_eq!(date.weekday(), DayOfWeek::Tuesday);
        assert_eq!(date.clock(), &Clock::from_hms(0, 0, 0));
    }

    #[test]
    fn weekday_wrap_increments_week() {
        let mut date = DateAndTime::new(3, DayOfWeek::Saturday, Clock::from_hms(23, 0, 0));
        date.tick(2.0 * 3600.0);
        assert_eq!(date.week(), 4);
        assert_eq!(date.weekday(), DayOfWeek::Sunday);
    }
}
