//! Engine-independent port of the time logic of `ClockScript.cs`.
//!
//! This is the clock the game actually runs on: `PresentTime` counts minutes
//! since midnight and 44 scripts read `Clock.HourTime`.  (The `Clock` /
//! `DateAndTime` classes are unused leftovers in the shipped game.)
//!
//! `ClockScript.Update` mixes time keeping with UI labels, bloom, trespass
//! colliders, the school bell, bathroom lights and the time-skip minigame.
//! Here only the state machine lives; [`SchoolClock::tick`] returns what
//! happened and the engine layer reacts to it.
//!
//! Fixed relative to the original:
//! * **Skipped periods.**  The original advances `Period` by at most one per
//!   frame and runs only the branch of the *current* hour.  After a time skip
//!   or a long frame (e.g. 8:00 → 14:00) it fires the afternoon-class branch
//!   three times and never runs the lunch or cleaning side effects.
//!   [`SchoolClock::tick`] reports every period crossed, in order, once.
//! * `GetWeekdayText` silently overwrote `Weekday`; [`weekday_text`] is pure.
//! * Minute rounding (see [`SchoolClock::minute`]).

use serde::{Deserialize, Serialize};

use crate::date_and_time::DayOfWeek;
use crate::enums::EnumInt;
use crate::math::Color;

/// `PresentTime` at which the school day ends (6:00 PM).
pub const END_OF_DAY_MINUTES: f32 = 1080.0;
/// `LateStudent && HourTime > 7.9f`.
pub const LATE_STUDENT_HOUR: f32 = 7.9;
/// `HourTime > 16.75f` triggers sleuthing (`SleuthPhase = 3`).
pub const SLEUTH_HOUR: f32 = 16.75;

/// Scene-serialized defaults of `ClockScript`.  The real values live in the
/// SchoolScene asset; these are placeholders until that data is extracted.
pub const DEFAULT_START_HOUR: f32 = 7.0;
pub const DEFAULT_TIME_SPEED: f32 = 60.0;

/// The value of `ClockScript.Period` after entering each period.
#[repr(i32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum SchoolPeriod {
    BeforeClass = 1,
    MorningClass = 2,
    Lunch = 3,
    AfternoonClass = 4,
    Cleaning = 5,
    AfterSchool = 6,
}

impl SchoolPeriod {
    pub const ALL: [Self; 6] = [
        Self::BeforeClass,
        Self::MorningClass,
        Self::Lunch,
        Self::AfternoonClass,
        Self::Cleaning,
        Self::AfterSchool,
    ];

    /// First `HourTime` at which the period is active.
    pub fn start_hour(self) -> f32 {
        match self {
            Self::BeforeClass => f32::NEG_INFINITY,
            Self::MorningClass => 8.5,
            Self::Lunch => 13.0,
            Self::AfternoonClass => 13.5,
            Self::Cleaning => 15.5,
            Self::AfterSchool => 16.0,
        }
    }

    /// `PeriodLabel.text`.
    pub fn label(self) -> &'static str {
        match self {
            Self::BeforeClass => "BEFORE CLASS",
            Self::MorningClass | Self::AfternoonClass => "CLASS TIME",
            Self::Lunch => "LUNCH TIME",
            Self::Cleaning => "CLEANING TIME",
            Self::AfterSchool => "AFTER SCHOOL",
        }
    }

    /// Class periods enable the trespass zones (`ActivateTrespassZones`);
    /// the others disable them.
    pub fn is_class_time(self) -> bool {
        matches!(self, Self::MorningClass | Self::AfternoonClass)
    }

    pub fn for_hour(hour_time: f32) -> Self {
        Self::ALL
            .into_iter()
            .rev()
            .find(|period| hour_time >= period.start_hour())
            .unwrap_or(Self::BeforeClass)
    }

    pub fn from_index(index: i32) -> Option<Self> {
        Self::ALL.into_iter().find(|period| *period as i32 == index)
    }
}

/// What happened during one [`SchoolClock::tick`].
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ClockTick {
    /// `Minute != LastMinute`: refresh the time label, hands and lighting.
    pub minute_changed: bool,
    /// Periods entered this tick, in chronological order.
    pub entered_periods: Vec<SchoolPeriod>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SchoolClock {
    /// Minutes since midnight.
    present_time: f32,
    pub time_speed: f32,
    /// 0 before the first update, then a [`SchoolPeriod`] index.
    period: i32,
    /// Freezes time (end of day, cutscenes, ...).
    pub stop_time: bool,
    /// 1 = Monday ... 5 = Friday (`ClockScript.Weekday`).
    weekday: i32,
    week: i32,
    last_minute: f32,
}

impl SchoolClock {
    /// `ClockScript.Start` (time part).  Sunday is treated as Monday, and
    /// weekend days keep `Weekday = 0` exactly like the original.
    pub fn new(start_hour: f32, time_speed: f32, week: i32, weekday: DayOfWeek) -> Self {
        let weekday_index = match weekday {
            DayOfWeek::Monday | DayOfWeek::Sunday => 1,
            DayOfWeek::Tuesday => 2,
            DayOfWeek::Wednesday => 3,
            DayOfWeek::Thursday => 4,
            DayOfWeek::Friday => 5,
            DayOfWeek::Saturday => 0,
        };
        let mut clock = Self {
            present_time: start_hour * 60.0,
            time_speed,
            period: 0,
            stop_time: false,
            weekday: weekday_index,
            week,
            last_minute: f32::NAN,
        };
        clock.last_minute = clock.minute();
        clock
    }

    pub fn present_time(&self) -> f32 {
        self.present_time
    }

    /// Jump to a given time (debug menu, loading a save).  Periods are then
    /// reported by the next [`tick`](Self::tick).
    pub fn set_present_time(&mut self, minutes: f32) {
        self.present_time = minutes;
    }

    pub fn hour_time(&self) -> f32 {
        self.present_time / 60.0
    }

    pub fn hour(&self) -> f32 {
        (self.present_time / 60.0).floor()
    }

    /// The original computes `Floor((PresentTime / 60 - Hour) * 60)`, which
    /// loses precision and shows e.g. 3:04 at exactly `PresentTime = 905`.
    /// Subtracting whole hours in minutes is exact.
    pub fn minute(&self) -> f32 {
        (self.present_time - self.hour() * 60.0).floor()
    }

    pub fn period(&self) -> Option<SchoolPeriod> {
        SchoolPeriod::from_index(self.period)
    }

    pub fn weekday(&self) -> i32 {
        self.weekday
    }

    pub fn week(&self) -> i32 {
        self.week
    }

    /// `GameplayDay = Weekday + (Week - 1) * 5`.
    pub fn gameplay_day(&self) -> i32 {
        self.weekday + (self.week - 1) * 5
    }

    /// `PresentTime >= 1080`: the engine ends the day unless the player is
    /// busy (attacking, being noticed, ...) or the rival is confessing.
    pub fn is_end_of_day(&self) -> bool {
        self.present_time >= END_OF_DAY_MINUTES
    }

    /// The part of `ClockScript.Update` that ends the day.
    pub fn end_day(&mut self) {
        self.stop_time = true;
    }

    /// Advance by `dt` real seconds.
    pub fn tick(&mut self, dt: f32) -> ClockTick {
        if !self.stop_time {
            // Lunch runs at half speed.
            let speed = if self.period == SchoolPeriod::Lunch as i32 {
                self.time_speed * 0.5
            } else {
                self.time_speed
            };
            self.present_time += dt * (1.0 / 60.0) * speed;
        }
        let mut tick = ClockTick::default();
        let minute = self.minute();
        if minute != self.last_minute {
            self.last_minute = minute;
            tick.minute_changed = true;
        }
        let target = SchoolPeriod::for_hour(self.hour_time()) as i32;
        while self.period < target {
            self.period += 1;
            if let Some(period) = SchoolPeriod::from_index(self.period) {
                tick.entered_periods.push(period);
            }
        }
        tick
    }

    /// `UpdateClock`: `"7:05 AM"`, `"12:30 PM"`.
    pub fn time_text(&self) -> String {
        let hour = self.hour();
        let hour_number = if hour == 0.0 || hour == 12.0 {
            12.0
        } else if hour < 12.0 {
            hour
        } else {
            hour - 12.0
        };
        let minute = self.minute();
        format!(
            "{}:{:02}{}",
            hour_number as i32,
            minute as i32,
            if hour < 12.0 { " AM" } else { " PM" }
        )
    }

    /// `UpdateClockHands`: local Z rotation in degrees of (minute, hour).
    pub fn hand_angles(&self) -> (f32, f32) {
        (self.minute() * 6.0, self.hour() * 30.0)
    }

    /// `UpdateLighting`.
    pub fn lighting(&self) -> Lighting {
        lighting_at(self.present_time)
    }
}

/// `DayLabel.text`.
pub fn day_label(weekday: DayOfWeek, week: i32, eighties_tutorial: bool) -> String {
    if eighties_tutorial {
        weekday_text(weekday).to_owned()
    } else {
        format!("{}, WEEK {week}", weekday_text(weekday))
    }
}

/// `GetWeekdayText` without its hidden `Weekday` assignment.
pub fn weekday_text(weekday: DayOfWeek) -> &'static str {
    match weekday {
        DayOfWeek::Sunday => "SUNDAY",
        DayOfWeek::Monday => "MONDAY",
        DayOfWeek::Tuesday => "TUESDAY",
        DayOfWeek::Wednesday => "WEDNESDAY",
        DayOfWeek::Thursday => "THURSDAY",
        DayOfWeek::Friday => "FRIDAY",
        DayOfWeek::Saturday => "SATURDAY",
    }
}

/// Output of `UpdateLighting`.  `None` means the original leaves the value
/// untouched.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Lighting {
    /// `Sun.eulerAngles.z`.
    pub sun_angle_z: f32,
    pub main_light: Option<Color>,
    pub ambient: Color,
    pub skybox_tint: Option<Color>,
}

/// The sunset gradient starts at 3:30 PM and lasts 150 minutes.
pub fn lighting_at(present_time: f32) -> Lighting {
    const R: f32 = 0.149_019_6;
    const G: f32 = 0.403_921_54;
    const B: f32 = 181.0 / 255.0;
    let ambient_dim = 0.75;
    let sun_angle_z = -45.0 + 90.0 * (present_time - 420.0) / 660.0;
    if present_time > 930.0 {
        let p = (present_time - 930.0) / 150.0;
        let dim = (1.0 - ambient_dim) * (1.0 - p);
        let sky = 0.5 * (1.0 - p);
        Lighting {
            sun_angle_z,
            main_light: Some(Color::rgb(1.0 - R * p, 1.0 - G * p, 1.0 - B * p)),
            ambient: Color::rgb(1.0 - R * p - dim, 1.0 - G * p - dim, 1.0 - B * p - dim),
            skybox_tint: Some(Color::rgb(1.0 - R * p - sky, 1.0 - G * p - sky, 1.0 - B * p - sky)),
        }
    } else {
        Lighting {
            sun_angle_z,
            main_light: None,
            ambient: Color::rgb(ambient_dim, ambient_dim, ambient_dim),
            skybox_tint: None,
        }
    }
}

impl SchoolClock {
    /// Weekday as `DayOfWeek` (`0` maps to Saturday, like `GetWeekdayText`'s
    /// default branch).
    pub fn day_of_week(&self) -> DayOfWeek {
        DayOfWeek::from_i32(self.weekday).unwrap_or(DayOfWeek::Saturday)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn clock_at(hour: f32) -> SchoolClock {
        SchoolClock::new(hour, 60.0, 1, DayOfWeek::Monday)
    }

    #[test]
    fn first_tick_enters_before_class() {
        let mut clock = clock_at(7.0);
        let tick = clock.tick(0.0);
        assert_eq!(tick.entered_periods, vec![SchoolPeriod::BeforeClass]);
        assert_eq!(clock.time_text(), "7:00 AM");
        assert_eq!(clock.gameplay_day(), 1);
    }

    #[test]
    fn long_jump_reports_every_period_once_in_order() {
        let mut clock = clock_at(7.0);
        clock.tick(0.0);
        clock.set_present_time(14.0 * 60.0);
        let tick = clock.tick(0.0);
        assert_eq!(
            tick.entered_periods,
            vec![
                SchoolPeriod::MorningClass,
                SchoolPeriod::Lunch,
                SchoolPeriod::AfternoonClass
            ]
        );
        assert!(clock.tick(0.0).entered_periods.is_empty());
    }

    #[test]
    fn lunch_runs_at_half_speed() {
        let mut clock = clock_at(13.0);
        clock.tick(0.0);
        assert_eq!(clock.period(), Some(SchoolPeriod::Lunch));
        let before = clock.present_time();
        clock.tick(1.0);
        assert!((clock.present_time() - before - 0.5).abs() < 1e-4);
    }

    #[test]
    fn time_text_matches_update_clock() {
        assert_eq!(clock_at(0.0).time_text(), "12:00 AM");
        assert_eq!(clock_at(12.5).time_text(), "12:30 PM");
        let mut clock = clock_at(0.0);
        clock.set_present_time(905.0);
        assert_eq!(clock.time_text(), "3:05 PM");
    }

    #[test]
    fn end_of_day_and_stop() {
        let mut clock = clock_at(17.99);
        assert!(!clock.is_end_of_day());
        clock.tick(60.0);
        assert!(clock.is_end_of_day());
        clock.end_day();
        let t = clock.present_time();
        clock.tick(10.0);
        assert_eq!(clock.present_time(), t);
    }

    #[test]
    fn lighting_gradient() {
        let noon = lighting_at(720.0);
        assert_eq!(noon.main_light, None);
        assert_eq!(noon.ambient, Color::rgb(0.75, 0.75, 0.75));
        let dusk = lighting_at(1080.0);
        let light = dusk.main_light.unwrap();
        assert!((light.b - (1.0 - 181.0 / 255.0)).abs() < 1e-6);
        assert!((dusk.sun_angle_z - 45.0).abs() < 1e-4);
    }

    #[test]
    fn labels() {
        assert_eq!(day_label(DayOfWeek::Friday, 3, false), "FRIDAY, WEEK 3");
        assert_eq!(SchoolPeriod::for_hour(15.75).label(), "CLEANING TIME");
        assert!(SchoolPeriod::AfternoonClass.is_class_time());
    }
}
