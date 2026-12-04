//! Conversation menu: the first playable slice of the dialogue wheel.
//!
//! The original `SocialScript` / `TaskWindowScript` expose many actions.  This
//! module keeps the smaller first step promised by the README: talk to a
//! student and choose between complimenting them, asking for a favour and
//! saying goodbye.  The compliment opens the persona list from
//! [`crate::social`], so matching the student's personality still follows the
//! ported social rule.  All effects live in `social.rs`; this module only owns
//! the menu state and is independent from Bevy.

use serde::{Deserialize, Serialize};

use crate::enums::PersonaType;
use crate::persona::persona_name;

/// Provisional line shown by "Ask a favour" until the task window is wired to
/// the conversation UI.  The task rules already live in
/// [`crate::task_window`].
pub const FAVOR_LINE: &str = "Maybe later. I don't have a favor to ask right now.";

/// The entries of the main dialogue menu.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum DialogueOption {
    Compliment,
    Favor,
    Goodbye,
}

impl DialogueOption {
    pub fn label(self) -> &'static str {
        match self {
            Self::Compliment => "Elogiar",
            Self::Favor => "Pedir un favor",
            Self::Goodbye => "Despedirse",
        }
    }
}

pub const MAIN_OPTIONS: [DialogueOption; 3] = [
    DialogueOption::Compliment,
    DialogueOption::Favor,
    DialogueOption::Goodbye,
];

/// What confirming the current entry asks the game to do.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum DialogueCommand {
    /// Switch to the persona list.  The caller only does this when the
    /// student has not been complimented yet.
    OpenCompliment,
    Compliment(PersonaType),
    AskFavor,
    Goodbye,
}

/// Which list the dialogue box is showing.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum DialogueScreen {
    Main,
    Compliment,
}

/// State of one open conversation.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct DialogueSession {
    pub student_id: usize,
    pub screen: DialogueScreen,
    pub selected: usize,
    /// Personas offered by the compliment submenu.  Exactly one of them is
    /// the student's own persona; the other two are distractors.
    pub personas: [PersonaType; 3],
}

impl DialogueSession {
    pub fn new(student_id: usize, persona: PersonaType) -> Self {
        Self {
            student_id,
            screen: DialogueScreen::Main,
            selected: 0,
            personas: compliment_choices(student_id, persona),
        }
    }

    /// Labels for the current list, in display order.
    pub fn option_labels(&self) -> Vec<&'static str> {
        match self.screen {
            DialogueScreen::Main => MAIN_OPTIONS.iter().map(|option| option.label()).collect(),
            DialogueScreen::Compliment => self
                .personas
                .iter()
                .map(|persona| persona_name(*persona))
                .collect(),
        }
    }

    pub fn tap_up(&mut self) {
        self.selected = if self.selected == 0 {
            self.screen.len() - 1
        } else {
            self.selected - 1
        };
    }

    pub fn tap_down(&mut self) {
        self.selected = (self.selected + 1) % self.screen.len();
    }

    /// Confirms the highlighted entry.  Entering the compliment submenu and
    /// applying social effects is left to the caller.
    pub fn confirm(&mut self) -> Option<DialogueCommand> {
        match self.screen {
            DialogueScreen::Main => Some(match MAIN_OPTIONS.get(self.selected)? {
                DialogueOption::Compliment => DialogueCommand::OpenCompliment,
                DialogueOption::Favor => DialogueCommand::AskFavor,
                DialogueOption::Goodbye => DialogueCommand::Goodbye,
            }),
            DialogueScreen::Compliment => Some(DialogueCommand::Compliment(
                *self.personas.get(self.selected)?,
            )),
        }
    }

    pub fn open_compliment(&mut self) {
        self.screen = DialogueScreen::Compliment;
        self.selected = 0;
    }

    pub fn show_main(&mut self) {
        self.screen = DialogueScreen::Main;
        self.selected = 0;
    }

    /// Returns to the main list, or reports that the dialogue should close
    /// when the main list is already showing.
    pub fn back(&mut self) -> bool {
        match self.screen {
            DialogueScreen::Compliment => {
                self.show_main();
                false
            }
            DialogueScreen::Main => true,
        }
    }
}

impl DialogueScreen {
    fn len(self) -> usize {
        match self {
            Self::Main => MAIN_OPTIONS.len(),
            Self::Compliment => 3,
        }
    }
}

const COMPLIMENT_PERSONAS: [PersonaType; 18] = [
    PersonaType::Loner,
    PersonaType::TeachersPet,
    PersonaType::Heroic,
    PersonaType::Coward,
    PersonaType::Evil,
    PersonaType::SocialButterfly,
    PersonaType::Lovestruck,
    PersonaType::Dangerous,
    PersonaType::Strict,
    PersonaType::PhoneAddict,
    PersonaType::Fragile,
    PersonaType::Spiteful,
    PersonaType::Sleuth,
    PersonaType::Vengeful,
    PersonaType::Protective,
    PersonaType::Violent,
    PersonaType::LandlineUser,
    PersonaType::Nemesis,
];

/// Builds three deterministic choices with the student's persona among them.
/// The correct entry is rotated by student id so it is not always first.
/// Students without a persona get three ordinary distractors: picking any of
/// them is a wrong compliment, just like the original grid.
fn compliment_choices(student_id: usize, persona: PersonaType) -> [PersonaType; 3] {
    let index = COMPLIMENT_PERSONAS
        .iter()
        .position(|candidate| *candidate == persona)
        .unwrap_or(0);
    let len = COMPLIMENT_PERSONAS.len();
    // `PersonaType::None` is not part of the original grid; index 0 is used
    // only to pick distractors, never as a matching answer.
    let candidates = if persona == PersonaType::None {
        [
            COMPLIMENT_PERSONAS[0],
            COMPLIMENT_PERSONAS[1],
            COMPLIMENT_PERSONAS[2],
        ]
    } else {
        [
            COMPLIMENT_PERSONAS[index],
            COMPLIMENT_PERSONAS[(index + 1) % len],
            COMPLIMENT_PERSONAS[(index + 2) % len],
        ]
    };
    let mut choices = candidates;
    let shift = student_id % choices.len();
    choices.rotate_left(shift);
    choices
}

/// A short in-character reply used when the compliment matches the student's
/// persona and `SocialScript` does not hard-code a line for that student.
pub fn persona_reply(persona: PersonaType) -> &'static str {
    match persona {
        PersonaType::None => "Thanks.",
        PersonaType::Loner => "...thanks.",
        PersonaType::TeachersPet => "Thank you! That means a lot.",
        PersonaType::Heroic => "Thanks! I try to do the right thing.",
        PersonaType::Coward => "O-oh... thank you...",
        PersonaType::Evil => "Heh... you're not wrong.",
        PersonaType::SocialButterfly => "Aww, thank you! You're so sweet!",
        PersonaType::Lovestruck => "Ehehe... do you really mean that?",
        PersonaType::Dangerous => "Hmph. Not bad.",
        PersonaType::Strict => "Thank you. Now, back to class.",
        PersonaType::PhoneAddict => "Thanks! Hold on, one sec...",
        PersonaType::Fragile => "R-really? You mean it?",
        PersonaType::Spiteful => "...whatever. Thanks, I guess.",
        PersonaType::Sleuth => "Thanks. I'll keep that in mind.",
        PersonaType::Vengeful => "Heh. I'll remember that.",
        PersonaType::Protective => "Thanks. I look out for the people I care about.",
        PersonaType::Violent => "Ha! Thanks!",
        PersonaType::LandlineUser => "Oh! Thank you!",
        PersonaType::Nemesis => "...thanks.",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn main_menu_navigation_wraps() {
        let mut session = DialogueSession::new(4, PersonaType::Heroic);
        assert_eq!(session.screen, DialogueScreen::Main);
        assert_eq!(session.selected, 0);

        session.tap_up();
        assert_eq!(session.selected, 2);
        session.tap_down();
        assert_eq!(session.selected, 0);
    }

    #[test]
    fn main_confirm_maps_the_three_options() {
        let mut session = DialogueSession::new(4, PersonaType::Heroic);

        assert_eq!(session.confirm(), Some(DialogueCommand::OpenCompliment));
        session.tap_down();
        assert_eq!(session.confirm(), Some(DialogueCommand::AskFavor));
        session.tap_down();
        assert_eq!(session.confirm(), Some(DialogueCommand::Goodbye));
    }

    #[test]
    fn compliment_choices_contain_the_matching_persona_once() {
        for student_id in 1..=10 {
            let session = DialogueSession::new(student_id, PersonaType::Heroic);
            assert_eq!(
                session
                    .personas
                    .iter()
                    .filter(|persona| **persona == PersonaType::Heroic)
                    .count(),
                1
            );
            assert_eq!(
                session.personas[(3 - student_id % 3) % 3],
                PersonaType::Heroic
            );
        }
    }

    #[test]
    fn no_persona_students_get_only_distractors() {
        let session = DialogueSession::new(4, PersonaType::None);
        assert!(
            session
                .personas
                .iter()
                .all(|persona| *persona != PersonaType::None)
        );
    }

    #[test]
    fn compliment_screen_returns_the_selected_persona() {
        let mut session = DialogueSession::new(4, PersonaType::Heroic);
        session.open_compliment();
        assert_eq!(session.screen, DialogueScreen::Compliment);
        assert_eq!(session.selected, 0);

        session.tap_down();
        let expected = session.personas[1];
        assert_eq!(
            session.confirm(),
            Some(DialogueCommand::Compliment(expected))
        );
    }

    #[test]
    fn back_returns_to_main_then_requests_close() {
        let mut session = DialogueSession::new(4, PersonaType::Heroic);
        session.open_compliment();

        assert!(!session.back());
        assert_eq!(session.screen, DialogueScreen::Main);
        assert!(session.back());
    }

    #[test]
    fn labels_follow_the_current_screen() {
        let mut session = DialogueSession::new(4, PersonaType::Heroic);
        assert_eq!(
            session.option_labels(),
            vec!["Elogiar", "Pedir un favor", "Despedirse"]
        );

        session.open_compliment();
        let labels = session.option_labels();
        assert_eq!(labels.len(), 3);
        for persona in session.personas {
            assert!(labels.contains(&persona_name(persona)));
        }
    }

    #[test]
    fn every_persona_has_a_reply() {
        for persona in COMPLIMENT_PERSONAS {
            assert!(!persona_reply(persona).is_empty());
        }
        assert!(!persona_reply(PersonaType::None).is_empty());
        assert!(!FAVOR_LINE.is_empty());
    }
}
