use yandere_core::ddr::prompt::{PromptOutcome, StudentActivity, update_prompt};
use yandere_core::enums::NotificationType;
use yandere_core::notification::NotificationSystem;

const IN_EVENT: StudentActivity = StudentActivity {
    in_event: true,
    camera_reacting: false,
};
const CAMERA_REACTING: StudentActivity = StudentActivity {
    in_event: false,
    camera_reacting: true,
};

fn assert_custom_notices(notifications: &NotificationSystem, messages: &[&str]) {
    assert_eq!(notifications.count(), messages.len());
    let actual: Vec<_> = notifications
        .active()
        .map(|notice| {
            assert_eq!(notice.ty, NotificationType::Custom);
            notice.message.as_str()
        })
        .collect();
    assert_eq!(actual, messages);
}

#[test]
fn nonzero_fill_and_nan_leave_the_prompt_and_notifications_untouched() {
    let students = [None, Some(IN_EVENT)];
    let mut notifications = NotificationSystem::new(4);
    notifications.notify(NotificationType::Info, "Existing message");
    for original in [0.5, -0.5, f32::from_bits(1), f32::NAN] {
        let mut fill = original;
        assert_eq!(
            update_prompt(&mut fill, &students, 2, 0, &mut notifications),
            PromptOutcome::Idle
        );
        assert_eq!(fill.to_bits(), original.to_bits());
    }
    assert_eq!(notifications.count(), 1);
    let existing = notifications.active().next().unwrap();
    assert_eq!(existing.ty, NotificationType::Info);
    assert_eq!(existing.message, "Existing message");
}

#[test]
fn busy_students_at_either_endpoint_take_priority_over_visible_corpses() {
    for (id, activity) in [(1, IN_EVENT), (99, CAMERA_REACTING)] {
        let mut students = [const { None }; 100];
        students[id] = Some(activity);
        let mut notifications = NotificationSystem::new(4);
        let mut fill = -0.0;
        assert_eq!(
            update_prompt(&mut fill, &students, 1, 0, &mut notifications),
            PromptOutcome::StudentsBusy
        );
        assert_eq!(fill, 1.0);
        assert_eq!(
            update_prompt(&mut fill, &students, 1, 0, &mut notifications),
            PromptOutcome::Idle
        );
        assert_custom_notices(
            &notifications,
            &[
                "Try again in a few minutes.",
                "It's installing a firmware update.",
            ],
        );
    }
}

#[test]
fn missing_students_and_activity_outside_the_id_range_allow_play() {
    let mut students = [const { None }; 101];
    students[0] = Some(IN_EVENT);
    students[42] = Some(StudentActivity {
        in_event: false,
        camera_reacting: false,
    });
    students[100] = Some(CAMERA_REACTING);
    let mut notifications = NotificationSystem::new(4);
    for roster in [&students[..], &students[..3], &students[..0]] {
        let mut fill = 0.0;
        assert_eq!(
            update_prompt(&mut fill, roster, 0, 0, &mut notifications),
            PromptOutcome::BeginMinigame
        );
        assert_eq!(fill, 1.0);
    }
    assert_eq!(notifications.count(), 0);
}

#[test]
fn only_a_positive_wrapped_visible_corpse_count_blocks_dancing() {
    for (corpses, hidden, expected) in [
        (3, 2, PromptOutcome::VisibleCorpses),
        (2, 2, PromptOutcome::BeginMinigame),
        (1, 2, PromptOutcome::BeginMinigame),
        (i32::MIN, 1, PromptOutcome::VisibleCorpses),
        (i32::MAX, -1, PromptOutcome::BeginMinigame),
    ] {
        let mut fill = 0.0;
        let mut notifications = NotificationSystem::new(4);
        let outcome = update_prompt(&mut fill, &[], corpses, hidden, &mut notifications);
        assert_eq!(outcome, expected, "corpses={corpses}, hidden={hidden}");
        assert_eq!(fill, 1.0);
        if expected == PromptOutcome::VisibleCorpses {
            assert_custom_notices(
                &notifications,
                &[
                    "...while there are corpses at school.",
                    "You can't focus on dancing...",
                ],
            );
        } else {
            assert_eq!(notifications.count(), 0);
        }
    }
}

#[test]
fn zero_notification_capacity_still_returns_the_denial() {
    let mut notifications = NotificationSystem::new(0);
    let mut fill = 0.0;
    assert_eq!(
        update_prompt(&mut fill, &[], 1, 0, &mut notifications),
        PromptOutcome::VisibleCorpses
    );
    assert_eq!(fill, 1.0);
    assert_eq!(notifications.count(), 0);
}
