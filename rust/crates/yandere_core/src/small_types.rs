//! Ports of tiny data classes that have no behaviour of their own:
//! `Entity.cs`, `Phase.cs`, `RivalData.cs`, `SerializablePair.cs` /
//! `IntAndIntPair.cs` and the DDR minigame's `GameState.cs`.

use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use crate::enums::{DDRFinishStatus, DDRRating, DeathType, EntityType, GenderType, PhaseOfDay};

/// Data of the abstract `Entity` class.  `EntityType` is abstract in C#, so
/// concrete owners supply it through [`EntityKind`].  (The shipped assembly
/// contains no subclass.)
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Entity {
    gender: GenderType,
    death_type: DeathType,
}

impl Entity {
    pub fn new(gender: GenderType) -> Self {
        Self {
            gender,
            death_type: DeathType::None,
        }
    }

    pub fn gender(&self) -> GenderType {
        self.gender
    }

    pub fn death_type(&self) -> DeathType {
        self.death_type
    }

    pub fn set_death_type(&mut self, value: DeathType) {
        self.death_type = value;
    }
}

/// `public abstract EntityType EntityType { get; }`.
pub trait EntityKind {
    fn entity_type(&self) -> EntityType;
}

/// `Phase.cs`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Phase {
    kind: PhaseOfDay,
}

impl Phase {
    pub fn new(kind: PhaseOfDay) -> Self {
        Self { kind }
    }

    pub fn kind(&self) -> PhaseOfDay {
        self.kind
    }
}

/// `RivalData.cs`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RivalData {
    week: i32,
}

impl RivalData {
    pub fn new(week: i32) -> Self {
        Self { week }
    }

    pub fn week(&self) -> i32 {
        self.week
    }
}

/// `SerializablePair<T, U>`; the default constructor uses `default(T)`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct SerializablePair<T, U> {
    pub first: T,
    pub second: U,
}

impl<T, U> SerializablePair<T, U> {
    pub fn new(first: T, second: U) -> Self {
        Self { first, second }
    }
}

/// `IntAndIntPair`.
pub type IntAndIntPair = SerializablePair<i32, i32>;

/// `GameState.cs` from the DDR minigame.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GameState {
    pub score: i32,
    pub health: f32,
    pub longest_combo: i32,
    pub combo: i32,
    pub ratings: HashMap<DDRRating, i32>,
    /// C# leaves this at `default(DDRFinishStatus)`, i.e. `Complete`.
    pub finish_status: DDRFinishStatus,
}

impl Default for GameState {
    fn default() -> Self {
        Self::new()
    }
}

impl GameState {
    pub fn new() -> Self {
        let ratings = [
            DDRRating::Early,
            DDRRating::Good,
            DDRRating::Great,
            DDRRating::Miss,
            DDRRating::Ok,
            DDRRating::Perfect,
        ]
        .into_iter()
        .map(|rating| (rating, 0))
        .collect();
        Self {
            score: 0,
            health: 100.0,
            longest_combo: 0,
            combo: 0,
            ratings,
            finish_status: DDRFinishStatus::Complete,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_match_constructors() {
        let pair = IntAndIntPair::default();
        assert_eq!((pair.first, pair.second), (0, 0));
        let state = GameState::new();
        assert_eq!(state.health, 100.0);
        assert_eq!(state.ratings.len(), 6);
        assert!(state.ratings.values().all(|count| *count == 0));
        let mut entity = Entity::new(GenderType::Female);
        assert_eq!(entity.death_type(), DeathType::None);
        entity.set_death_type(DeathType::Drowning);
        assert_eq!(entity.death_type(), DeathType::Drowning);
    }
}
