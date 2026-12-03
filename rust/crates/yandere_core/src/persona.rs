//! Port of `Persona.cs` (`Persona.PersonaNames`).

use serde::{Deserialize, Serialize};

use crate::enums::PersonaType;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Persona {
    kind: PersonaType,
}

impl Persona {
    pub fn new(kind: PersonaType) -> Self {
        Self { kind }
    }

    pub fn kind(&self) -> PersonaType {
        self.kind
    }
}

/// `Persona.PersonaNames[type]`.  The dictionary covers every `PersonaType`.
pub fn persona_name(kind: PersonaType) -> &'static str {
    match kind {
        PersonaType::None => "None",
        PersonaType::Loner => "Loner",
        PersonaType::TeachersPet => "Teacher's Pet",
        PersonaType::Heroic => "Heroic",
        PersonaType::Coward => "Coward",
        PersonaType::Evil => "Evil",
        PersonaType::SocialButterfly => "Social Butterfly",
        PersonaType::Lovestruck => "Lovestruck",
        PersonaType::Dangerous => "Dangerous",
        PersonaType::Strict => "Strict",
        PersonaType::PhoneAddict => "Phone Addict",
        PersonaType::Fragile => "Fragile",
        PersonaType::Spiteful => "Spiteful",
        PersonaType::Sleuth => "Sleuth",
        PersonaType::Vengeful => "Vengeful",
        PersonaType::Protective => "Protective",
        PersonaType::Violent => "Violent",
        PersonaType::LandlineUser => "Snitch",
        PersonaType::Nemesis => "?????",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names() {
        assert_eq!(persona_name(PersonaType::TeachersPet), "Teacher's Pet");
        assert_eq!(persona_name(PersonaType::LandlineUser), "Snitch");
        assert_eq!(Persona::new(PersonaType::Evil).kind(), PersonaType::Evil);
    }
}
