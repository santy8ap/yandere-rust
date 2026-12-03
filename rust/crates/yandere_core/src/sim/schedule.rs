//! NPC daily schedules: an ordered list of "from this time on, be at this
//! place doing this".
//!
//! Locations are named keys, not coordinates, so schedules stay plain data
//! (hand-written JSON, save files) and survive level edits.  The game layer
//! resolves each [`LocationKey`] to a world position.

use std::fmt;
use std::str::FromStr;

use serde::{Deserialize, Serialize};

/// Minutes since midnight, `0..1440`.  Minute precision is all a schedule
/// needs.  Serialised as `"HH:MM"` so schedule files are readable.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct TimeOfDay(u16);

impl TimeOfDay {
    pub const MINUTES_PER_DAY: u16 = 24 * 60;

    /// `TimeOfDay::hm(7, 30)` is 7:30.  Fails to compile in a `const` context
    /// when out of range.
    pub const fn hm(hour: u16, minute: u16) -> Self {
        assert!(hour < 24 && minute < 60, "time of day out of range");
        Self(hour * 60 + minute)
    }

    /// From fractional minutes since midnight (what most game clocks store).
    /// Wraps past midnight; NaN maps to 00:00.
    pub fn from_minutes_f32(minutes: f32) -> Self {
        let wrapped = minutes.floor().rem_euclid(f32::from(Self::MINUTES_PER_DAY));
        Self(wrapped as u16)
    }

    pub const fn minutes(self) -> u16 {
        self.0
    }

    pub const fn hour(self) -> u16 {
        self.0 / 60
    }

    pub const fn minute(self) -> u16 {
        self.0 % 60
    }
}

impl fmt::Display for TimeOfDay {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:02}:{:02}", self.hour(), self.minute())
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ParseTimeError(String);

impl fmt::Display for ParseTimeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "expected a time as \"HH:MM\", got {:?}", self.0)
    }
}

impl std::error::Error for ParseTimeError {}

impl FromStr for TimeOfDay {
    type Err = ParseTimeError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let err = || ParseTimeError(s.to_owned());
        let (h, m) = s.split_once(':').ok_or_else(err)?;
        let hour: u16 = h.parse().map_err(|_| err())?;
        let minute: u16 = m.parse().map_err(|_| err())?;
        if hour >= 24 || minute >= 60 {
            return Err(err());
        }
        Ok(Self(hour * 60 + minute))
    }
}

impl TryFrom<String> for TimeOfDay {
    type Error = ParseTimeError;

    fn try_from(s: String) -> Result<Self, Self::Error> {
        s.parse()
    }
}

impl From<TimeOfDay> for String {
    fn from(time: TimeOfDay) -> Self {
        time.to_string()
    }
}

/// A named place in the level (`"classroom_a"`, `"rooftop"`).
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct LocationKey(pub String);

impl LocationKey {
    pub fn new(key: impl Into<String>) -> Self {
        Self(key.into())
    }
}

impl fmt::Display for LocationKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// What the NPC does once it reaches the entry's location.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Activity {
    Idle,
    Socialize,
    Study,
    Eat,
    Club,
    Clean,
    GoHome,
}

/// "From `start` on, be at `location` doing `activity`" — until the next
/// entry starts.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ScheduleEntry {
    pub start: TimeOfDay,
    pub location: LocationKey,
    pub activity: Activity,
}

impl ScheduleEntry {
    pub fn new(start: TimeOfDay, location: impl Into<String>, activity: Activity) -> Self {
        Self {
            start,
            location: LocationKey::new(location),
            activity,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ScheduleError {
    Empty,
    /// Two entries start at the same minute, so which one wins is ambiguous.
    DuplicateStart(TimeOfDay),
}

impl fmt::Display for ScheduleError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Empty => f.write_str("a schedule needs at least one entry"),
            Self::DuplicateStart(time) => write!(f, "two schedule entries start at {time}"),
        }
    }
}

impl std::error::Error for ScheduleError {}

/// One NPC's day.  Always non-empty and sorted by start time with no
/// duplicate starts, which [`Schedule::new`] and deserialisation enforce.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(try_from = "Vec<ScheduleEntry>", into = "Vec<ScheduleEntry>")]
pub struct Schedule {
    entries: Vec<ScheduleEntry>,
}

impl Schedule {
    /// Entries may come in any order; they are sorted by start time.
    pub fn new(mut entries: Vec<ScheduleEntry>) -> Result<Self, ScheduleError> {
        if entries.is_empty() {
            return Err(ScheduleError::Empty);
        }
        entries.sort_by_key(|entry| entry.start);
        if let Some(pair) = entries.windows(2).find(|pair| pair[0].start == pair[1].start) {
            return Err(ScheduleError::DuplicateStart(pair[0].start));
        }
        Ok(Self { entries })
    }

    /// Index of the entry in effect at `now`: the last one that started at
    /// or before it.  `None` before the first entry (the NPC hasn't arrived).
    pub fn active_index(&self, now: TimeOfDay) -> Option<usize> {
        self.entries
            .partition_point(|entry| entry.start <= now)
            .checked_sub(1)
    }

    pub fn active(&self, now: TimeOfDay) -> Option<&ScheduleEntry> {
        self.active_index(now).map(|index| &self.entries[index])
    }

    pub fn entry(&self, index: usize) -> Option<&ScheduleEntry> {
        self.entries.get(index)
    }

    pub fn entries(&self) -> &[ScheduleEntry] {
        &self.entries
    }
}

impl TryFrom<Vec<ScheduleEntry>> for Schedule {
    type Error = ScheduleError;

    fn try_from(entries: Vec<ScheduleEntry>) -> Result<Self, Self::Error> {
        Self::new(entries)
    }
}

impl From<Schedule> for Vec<ScheduleEntry> {
    fn from(schedule: Schedule) -> Self {
        schedule.entries
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn day() -> Schedule {
        // Deliberately out of order.
        Schedule::new(vec![
            ScheduleEntry::new(TimeOfDay::hm(12, 0), "cafeteria", Activity::Eat),
            ScheduleEntry::new(TimeOfDay::hm(7, 0), "gate", Activity::Idle),
            ScheduleEntry::new(TimeOfDay::hm(8, 0), "classroom_a", Activity::Study),
        ])
        .unwrap()
    }

    #[test]
    fn active_entry_follows_the_clock() {
        let schedule = day();
        assert_eq!(schedule.active_index(TimeOfDay::hm(6, 59)), None);
        assert_eq!(schedule.active_index(TimeOfDay::hm(7, 0)), Some(0));
        assert_eq!(schedule.active_index(TimeOfDay::hm(7, 59)), Some(0));
        assert_eq!(schedule.active_index(TimeOfDay::hm(8, 0)), Some(1));
        assert_eq!(
            schedule.active(TimeOfDay::hm(23, 0)).map(|e| e.activity),
            Some(Activity::Eat)
        );
    }

    #[test]
    fn rejects_empty_and_duplicate_starts() {
        assert_eq!(Schedule::new(vec![]), Err(ScheduleError::Empty));
        let twice = vec![
            ScheduleEntry::new(TimeOfDay::hm(9, 0), "a", Activity::Idle),
            ScheduleEntry::new(TimeOfDay::hm(9, 0), "b", Activity::Idle),
        ];
        assert_eq!(
            Schedule::new(twice),
            Err(ScheduleError::DuplicateStart(TimeOfDay::hm(9, 0)))
        );
    }

    #[test]
    fn time_of_day_parsing_and_wrapping() {
        assert_eq!("07:30".parse(), Ok(TimeOfDay::hm(7, 30)));
        assert!("24:00".parse::<TimeOfDay>().is_err());
        assert!("7h30".parse::<TimeOfDay>().is_err());
        assert_eq!(TimeOfDay::from_minutes_f32(450.9), TimeOfDay::hm(7, 30));
        assert_eq!(TimeOfDay::from_minutes_f32(1440.0 + 61.0), TimeOfDay::hm(1, 1));
        assert_eq!(TimeOfDay::from_minutes_f32(f32::NAN), TimeOfDay::hm(0, 0));
    }

    #[test]
    fn json_is_readable_and_validated() {
        let json = r#"[
            {"start": "08:00", "location": "classroom_a", "activity": "Study"},
            {"start": "07:00", "location": "gate", "activity": "Idle"}
        ]"#;
        let schedule: Schedule = serde_json::from_str(json).unwrap();
        assert_eq!(schedule.entries()[0].start, TimeOfDay::hm(7, 0));

        let round_trip = serde_json::to_string(&schedule).unwrap();
        assert!(round_trip.contains(r#""start":"07:00""#));

        assert!(serde_json::from_str::<Schedule>("[]").is_err());
    }
}
