//! Port of `IScheduledEventTime.cs` and its four implementations:
//! `SpecificEventTime.cs`, `TimeOfDayEventTime.cs`, `DayEventTime.cs` and
//! `WeekEventTime.cs`.
//!
//! The C# code compares `DayOfWeek` and `TimeOfDay` with `<` / `>`, which
//! compares their underlying integer values.  The Rust enums do not derive
//! `Ord`, so the comparisons go through `EnumInt::as_i32` explicitly.

use serde::{Deserialize, Serialize};

use crate::clock::Clock;
use crate::date_and_time::{DateAndTime, DayOfWeek};
use crate::enums::{EnumInt, ScheduledEventTimeType, TimeOfDay};

/// `IScheduledEventTime`.
pub trait ScheduledEventTime {
    fn schedule_type(&self) -> ScheduledEventTimeType;
    fn occurring_now(&self, current_time: &DateAndTime) -> bool;
    fn occurs_in_the_future(&self, current_time: &DateAndTime) -> bool;
    fn occurred_in_the_past(&self, current_time: &DateAndTime) -> bool;
}

/// `SpecificEventTime`: a clock range `[start_clock, end_clock)` on one day.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SpecificEventTime {
    week: i32,
    weekday: DayOfWeek,
    start_clock: Clock,
    end_clock: Clock,
}

impl SpecificEventTime {
    pub fn new(week: i32, weekday: DayOfWeek, start_clock: Clock, end_clock: Clock) -> Self {
        Self {
            week,
            weekday,
            start_clock,
            end_clock,
        }
    }
}

impl ScheduledEventTime for SpecificEventTime {
    fn schedule_type(&self) -> ScheduledEventTimeType {
        ScheduledEventTimeType::Specific
    }

    fn occurring_now(&self, current_time: &DateAndTime) -> bool {
        let same_week = current_time.week() == self.week;
        let same_day = current_time.weekday() == self.weekday;
        let clock = current_time.clock();
        let in_range = clock.total_seconds() >= self.start_clock.total_seconds()
            && clock.total_seconds() < self.end_clock.total_seconds();
        same_week & same_day & in_range
    }

    fn occurs_in_the_future(&self, current_time: &DateAndTime) -> bool {
        if current_time.week() == self.week {
            if current_time.weekday() == self.weekday {
                return current_time.clock().total_seconds() < self.start_clock.total_seconds();
            }
            return current_time.weekday().as_i32() < self.weekday.as_i32();
        }
        current_time.week() < self.week
    }

    fn occurred_in_the_past(&self, current_time: &DateAndTime) -> bool {
        if current_time.week() == self.week {
            if current_time.weekday() == self.weekday {
                return current_time.clock().total_seconds() >= self.end_clock.total_seconds();
            }
            return current_time.weekday().as_i32() > self.weekday.as_i32();
        }
        current_time.week() > self.week
    }
}

/// `TimeOfDayEventTime`: one `TimeOfDay` slot on one day.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TimeOfDayEventTime {
    week: i32,
    weekday: DayOfWeek,
    time_of_day: TimeOfDay,
}

impl TimeOfDayEventTime {
    pub fn new(week: i32, weekday: DayOfWeek, time_of_day: TimeOfDay) -> Self {
        Self {
            week,
            weekday,
            time_of_day,
        }
    }
}

impl ScheduledEventTime for TimeOfDayEventTime {
    fn schedule_type(&self) -> ScheduledEventTimeType {
        ScheduledEventTimeType::TimeOfDay
    }

    fn occurring_now(&self, current_time: &DateAndTime) -> bool {
        let same_week = current_time.week() == self.week;
        let same_day = current_time.weekday() == self.weekday;
        let same_time = current_time.clock().time_of_day() == self.time_of_day;
        same_week & same_day & same_time
    }

    fn occurs_in_the_future(&self, current_time: &DateAndTime) -> bool {
        if current_time.week() == self.week {
            if current_time.weekday() == self.weekday {
                return current_time.clock().time_of_day().as_i32() < self.time_of_day.as_i32();
            }
            return current_time.weekday().as_i32() < self.weekday.as_i32();
        }
        current_time.week() < self.week
    }

    fn occurred_in_the_past(&self, current_time: &DateAndTime) -> bool {
        if current_time.week() == self.week {
            if current_time.weekday() == self.weekday {
                return current_time.clock().time_of_day().as_i32() > self.time_of_day.as_i32();
            }
            return current_time.weekday().as_i32() > self.weekday.as_i32();
        }
        current_time.week() > self.week
    }
}

/// `DayEventTime`: a whole day.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct DayEventTime {
    week: i32,
    weekday: DayOfWeek,
}

impl DayEventTime {
    pub fn new(week: i32, weekday: DayOfWeek) -> Self {
        Self { week, weekday }
    }
}

impl ScheduledEventTime for DayEventTime {
    fn schedule_type(&self) -> ScheduledEventTimeType {
        ScheduledEventTimeType::Day
    }

    fn occurring_now(&self, current_time: &DateAndTime) -> bool {
        if current_time.week() == self.week {
            return current_time.weekday() == self.weekday;
        }
        false
    }

    fn occurs_in_the_future(&self, current_time: &DateAndTime) -> bool {
        if current_time.week() == self.week {
            return current_time.weekday().as_i32() < self.weekday.as_i32();
        }
        current_time.week() < self.week
    }

    fn occurred_in_the_past(&self, current_time: &DateAndTime) -> bool {
        if current_time.week() == self.week {
            return current_time.weekday().as_i32() > self.weekday.as_i32();
        }
        current_time.week() > self.week
    }
}

/// `WeekEventTime`: a whole week.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct WeekEventTime {
    week: i32,
}

impl WeekEventTime {
    pub fn new(week: i32) -> Self {
        Self { week }
    }
}

impl ScheduledEventTime for WeekEventTime {
    fn schedule_type(&self) -> ScheduledEventTimeType {
        ScheduledEventTimeType::Week
    }

    fn occurring_now(&self, current_time: &DateAndTime) -> bool {
        current_time.week() == self.week
    }

    fn occurs_in_the_future(&self, current_time: &DateAndTime) -> bool {
        current_time.week() < self.week
    }

    fn occurred_in_the_past(&self, current_time: &DateAndTime) -> bool {
        current_time.week() > self.week
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(week: i32, weekday: DayOfWeek, h: i32, m: i32) -> DateAndTime {
        DateAndTime::new(week, weekday, Clock::from_hms(h, m, 0))
    }

    #[test]
    fn specific_range_is_half_open() {
        let event = SpecificEventTime::new(
            1,
            DayOfWeek::Monday,
            Clock::from_hms(8, 0, 0),
            Clock::from_hms(9, 0, 0),
        );
        assert!(event.occurs_in_the_future(&at(1, DayOfWeek::Monday, 7, 59)));
        assert!(event.occurring_now(&at(1, DayOfWeek::Monday, 8, 0)));
        assert!(event.occurring_now(&at(1, DayOfWeek::Monday, 8, 59)));
        assert!(!event.occurring_now(&at(1, DayOfWeek::Monday, 9, 0)));
        assert!(event.occurred_in_the_past(&at(1, DayOfWeek::Monday, 9, 0)));
        // Weekday ordering follows System.DayOfWeek (Sunday = 0).
        assert!(event.occurs_in_the_future(&at(1, DayOfWeek::Sunday, 12, 0)));
        assert!(event.occurred_in_the_past(&at(1, DayOfWeek::Tuesday, 0, 0)));
        assert!(event.occurs_in_the_future(&at(0, DayOfWeek::Saturday, 0, 0)));
        assert!(event.occurred_in_the_past(&at(2, DayOfWeek::Sunday, 0, 0)));
    }

    #[test]
    fn time_of_day_uses_enum_order() {
        let now = at(1, DayOfWeek::Monday, 12, 0);
        let slot = now.clock().time_of_day();
        let event = TimeOfDayEventTime::new(1, DayOfWeek::Monday, slot);
        assert!(event.occurring_now(&now));
        assert!(!event.occurs_in_the_future(&now));
        assert!(!event.occurred_in_the_past(&now));
        let midnight = TimeOfDayEventTime::new(1, DayOfWeek::Monday, TimeOfDay::Midnight);
        assert!(midnight.occurred_in_the_past(&now));
    }

    #[test]
    fn day_and_week() {
        let now = at(3, DayOfWeek::Wednesday, 10, 0);
        assert!(DayEventTime::new(3, DayOfWeek::Wednesday).occurring_now(&now));
        assert!(DayEventTime::new(3, DayOfWeek::Thursday).occurs_in_the_future(&now));
        assert!(DayEventTime::new(2, DayOfWeek::Friday).occurred_in_the_past(&now));
        assert!(WeekEventTime::new(3).occurring_now(&now));
        assert!(WeekEventTime::new(4).occurs_in_the_future(&now));
        assert!(WeekEventTime::new(2).occurred_in_the_past(&now));
        assert_eq!(WeekEventTime::new(1).schedule_type(), ScheduledEventTimeType::Week);
    }
}
