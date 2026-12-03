use yandere_core::achievement_popup::{AchievementEntry, AchievementPopup};
use yandere_core::title_checklist::grid::{GridInput, IconParent, IconTransform};
use yandere_core::title_checklist::{
    ChecklistExit, ChecklistFrame, ChecklistInput, ResetMode, TitleChecklist,
};
use yandere_core::{game_globals, math::Vector3, option_globals, prefs};

fn no_icon(_: usize) -> IconTransform {
    panic!("no icon should be examined on this frame")
}

fn menu_frame(menu: &mut TitleChecklist, input: ChecklistInput) -> ChecklistFrame {
    menu.update(input, 4.0, 0.05, no_icon, || {
        panic!("unexpected popup reset")
    })
}

fn confirm() -> ChecklistInput {
    ChecklistInput {
        confirm: true,
        ..Default::default()
    }
}

#[test]
fn scene_start_reveals_one_based_flags_equal_to_one_and_keeps_the_snapshot() {
    prefs::reset();
    for key in ["Attack", "HeadHunter", "Alphabet", "Dance", "S+"] {
        prefs::set_int(key, 1);
    }
    prefs::set_int("HeadsHunted", 1);
    prefs::set_int("WeaponMaster", -1);
    prefs::set_int("Amai", 2);
    let menu = TitleChecklist::default();
    assert_eq!(menu.revealed_slots(), &[1, 21, 25, 27, 48]);
    prefs::set_int("Dance", 0);
    assert_eq!(menu.revealed_slots(), &[1, 21, 25, 27, 48]);
    assert_eq!(TitleChecklist::default().revealed_slots(), &[1, 21, 25, 48]);
}

#[test]
fn action_priority_and_speed_gate_use_the_newly_selected_icon() {
    prefs::reset();
    let mut menu = TitleChecklist::default();
    let input = ChecklistInput {
        directions: GridInput {
            right: true,
            ..Default::default()
        },
        reset: true,
        back: true,
        reset_other_preferences: true,
        ..confirm()
    };
    for speed in [f32::NAN, 3.0] {
        let frame = menu.update(input, speed, 0.05, no_icon, || unreachable!());
        assert!(!frame.show_prompts);
        assert_eq!(menu.confirmation(), None);
    }
    let transform = IconTransform {
        position: Vector3::ZERO,
        scale: Vector3::new(0.195, 0.195, 0.195),
    };
    let frame = menu.update(
        input,
        3.0_f32.next_up(),
        0.05,
        |slot| {
            assert_eq!(slot, 4);
            transform
        },
        || unreachable!(),
    );
    assert_eq!(frame.icon.unwrap().reparent, Some(IconParent::Examined));
    assert!(frame.show_prompts);
    assert_eq!(frame.exit, None);
    let frame = menu.update(input, 0.0, 0.1, |_| transform, || unreachable!());
    assert_eq!(frame.icon.unwrap().reparent, Some(IconParent::Icons));
    assert_eq!(menu.grid().selected_slot(), 4);
    menu.update(input, 0.0, 0.1, |_| transform, || unreachable!());
    let back = ChecklistInput {
        back: true,
        reset_other_preferences: true,
        ..Default::default()
    };
    assert_eq!(menu_frame(&mut menu, back).exit, Some(ChecklistExit::Title));
    assert_eq!(menu_frame(&mut menu, input).exit, None);
    menu.reopen();
    assert_eq!(menu.grid().selected_slot(), 4);
    menu_frame(
        &mut menu,
        ChecklistInput {
            reset: true,
            ..back
        },
    );
    assert_eq!(menu.confirmation(), Some((ResetMode::Checklist, 0)));
}

#[test]
fn checklist_reset_requires_ten_new_confirmations_and_clears_popup_history() {
    prefs::reset();
    prefs::set_int("Dance", 1);
    prefs::set_int("HeadsHunted", 7);
    prefs::set_int("a", 1);
    prefs::set_string("Unrelated", "keep me");
    let mut popup = AchievementPopup::new(
        ["", "Dance"]
            .map(|key| AchievementEntry::<()> {
                key: key.into(),
                label: None,
                icon: None,
            })
            .into(),
    );
    let mut menu = TitleChecklist::default();
    let reset = ChecklistInput {
        reset: true,
        ..Default::default()
    };
    let back = ChecklistInput {
        back: true,
        ..Default::default()
    };
    menu_frame(&mut menu, reset);
    menu_frame(&mut menu, confirm());
    assert!(menu_frame(&mut menu, back).show_prompts);
    assert_eq!(menu.confirmation(), None);
    menu_frame(&mut menu, reset);
    for i in 1..=9 {
        // In the dialog Confirm takes priority over Back, independent of title speed.
        let frame = menu.update(
            ChecklistInput {
                back: true,
                ..confirm()
            },
            0.0,
            0.0,
            no_icon,
            || unreachable!(),
        );
        assert_eq!(frame.exit, None);
        assert_eq!(menu.confirmation(), Some((ResetMode::Checklist, i)));
    }
    assert_eq!(prefs::get_int("HeadsHunted"), 7);
    let frame = menu.update(confirm(), 0.0, 0.0, no_icon, || popup.reset_previous());
    assert_eq!(frame.exit, Some(ChecklistExit::ResolutionScene));
    assert_eq!(prefs::get_int("Dance"), 0);
    assert_eq!(prefs::get_int("HeadsHunted"), 0);
    assert_eq!(prefs::get_int("a"), 1);
    assert_eq!(prefs::get_string("Unrelated"), "keep me");
    assert!(prefs::has_key("S+"));
    assert_eq!(menu_frame(&mut menu, confirm()).exit, None);
    popup.update(1.0, 0.0);
    assert!(popup.visible().is_none());
}

#[test]
fn global_reset_preserves_signed_counts_and_materializes_missing_progress_keys() {
    prefs::reset();
    game_globals::set_profile(2);
    prefs::set_int("Dance", 1);
    prefs::set_int("Robot", -5);
    prefs::set_int("HeadsHunted", 9);
    prefs::set_int("a", 1);
    prefs::set_string("Unrelated", "discard");
    let mut menu = TitleChecklist::default();
    menu_frame(
        &mut menu,
        ChecklistInput {
            reset_other_preferences: true,
            ..Default::default()
        },
    );
    assert_eq!(menu.confirmation(), Some((ResetMode::OtherPreferences, 0)));
    for _ in 0..9 {
        assert_eq!(menu_frame(&mut menu, confirm()).exit, None);
    }
    assert!(prefs::has_key("Unrelated"));
    assert!(!prefs::has_key("HeadHunter"));
    assert_eq!(
        menu_frame(&mut menu, confirm()).exit,
        Some(ChecklistExit::ResolutionScene)
    );
    assert_eq!(prefs::get_int("Dance"), 1);
    assert_eq!(prefs::get_int("HeadsHunted"), 9);
    assert_eq!(prefs::get_int("Robot"), -5);
    assert!(prefs::has_key("HeadHunter"));
    assert!(!prefs::has_key("a"));
    assert!(!prefs::has_key("Unrelated"));
    assert!(option_globals::disable_scanlines());
    assert_eq!(prefs::get_int("Profile_0_DisableScanlines"), 1);
    assert_eq!(prefs::keys().len(), 50);
}
