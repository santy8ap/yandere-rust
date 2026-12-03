//! Entry conditions for the school's dance machine.

use crate::{enums::NotificationType, notification::NotificationSystem};

/// Student activity that can delay entry to the dance minigame.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct StudentActivity {
    pub in_event: bool,
    pub camera_reacting: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PromptOutcome {
    Idle,
    StudentsBusy,
    VisibleCorpses,
    /// The scene should open the minigame's level selection screen.
    BeginMinigame,
}

/// Consume a completed prompt (zero fill) and reset its fill to one.
///
/// Roster indices are numeric student IDs. Only occupied slots in 1..=99
/// participate. Missing slots in a short roster count as absent.
pub fn update_prompt(
    fill: &mut f32,
    students_by_id: &[Option<StudentActivity>],
    corpses: i32,
    hidden_corpses: i32,
    notifications: &mut NotificationSystem,
) -> PromptOutcome {
    if *fill != 0.0 {
        return PromptOutcome::Idle;
    }
    *fill = 1.0;

    if students_by_id
        .iter()
        .skip(1)
        .take(99)
        .flatten()
        .any(|student| student.in_event || student.camera_reacting)
    {
        notifications.notify(NotificationType::Custom, "Try again in a few minutes.");
        notifications.notify(
            NotificationType::Custom,
            "It's installing a firmware update.",
        );
        return PromptOutcome::StudentsBusy;
    }

    if corpses.wrapping_sub(hidden_corpses) > 0 {
        notifications.notify(
            NotificationType::Custom,
            "...while there are corpses at school.",
        );
        notifications.notify(NotificationType::Custom, "You can't focus on dancing...");
        return PromptOutcome::VisibleCorpses;
    }

    PromptOutcome::BeginMinigame
}
