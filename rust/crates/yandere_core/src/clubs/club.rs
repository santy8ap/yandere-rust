//! Port of `Club.cs` (`Club.ClubNames` and `Club.TeacherClubNames`).

use serde::{Deserialize, Serialize};

use crate::enums::ClubType;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Club {
    kind: ClubType,
}

impl Club {
    pub fn new(kind: ClubType) -> Self {
        Self { kind }
    }

    pub fn kind(&self) -> ClubType {
        self.kind
    }

    pub fn set_kind(&mut self, value: ClubType) {
        self.kind = value;
    }
}

/// `Club.ClubNames[type]`.
///
/// The original dictionary has no entry for the teacher club types
/// (`Teacher` .. `Headmaster`); indexing it with one of those throws
/// `KeyNotFoundException`, which is `None` here.
pub fn club_name(kind: ClubType) -> Option<&'static str> {
    Some(match kind {
        ClubType::None => "No Club",
        ClubType::Cooking => "Cooking",
        ClubType::Drama => "Drama",
        ClubType::Occult => "Occult",
        ClubType::Art => "Art",
        ClubType::LightMusic => "Light Music",
        ClubType::MartialArts => "Martial Arts",
        ClubType::Photography => "Photography",
        ClubType::Science => "Science",
        ClubType::Sports => "Sports",
        ClubType::Gardening => "Gardening",
        ClubType::Gaming => "Gaming",
        ClubType::Council => "Student Council",
        ClubType::Delinquent => "Delinquent",
        ClubType::Bully => "No Club",
        ClubType::Newspaper => "Newspaper",
        ClubType::Nemesis => "?????",
        ClubType::Teacher
        | ClubType::GymTeacher
        | ClubType::Nurse
        | ClubType::Counselor
        | ClubType::Headmaster => return None,
    })
}

/// `Club.TeacherClubNames[key]`.
pub fn teacher_club_name(key: i32) -> Option<&'static str> {
    Some(match key {
        0 => "Gym Teacher",
        1 => "School Nurse",
        2 => "Guidance Counselor",
        3 => "Headmaster",
        4 => "?????",
        11 => "Teacher of Class 1-1",
        12 => "Teacher of Class 1-2",
        21 => "Teacher of Class 2-1",
        22 => "Teacher of Class 2-2",
        31 => "Teacher of Class 3-1",
        32 => "Teacher of Class 3-2",
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names() {
        assert_eq!(club_name(ClubType::Council), Some("Student Council"));
        assert_eq!(club_name(ClubType::Bully), Some("No Club"));
        assert_eq!(club_name(ClubType::Headmaster), None);
        assert_eq!(teacher_club_name(21), Some("Teacher of Class 2-1"));
        assert_eq!(teacher_club_name(5), None);
    }
}
