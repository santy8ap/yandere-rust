use yandere_core::ddr::level_select::{LevelSelector, SelectInput};

#[test]
fn opening_requires_a_neutral_confirm_axis_before_reading_taps() {
    let mut menu = LevelSelector::default();
    menu.open(3);
    for axis in [1.0, -0.5, f32::NAN] {
        let input = SelectInput {
            confirm_axis: axis,
            right: true,
            confirm: true,
            cancel: true,
            ..Default::default()
        };
        let actions = menu.update(input, 4.0, 1.0);
        assert_eq!(menu.selected_index(), Some(0));
        assert_eq!(actions.load_level, None);
        assert!(!actions.boot_out);
    }
    let actions = menu.update(
        SelectInput {
            confirm_axis: -0.0,
            right: true,
            confirm: true,
            ..Default::default()
        },
        0.0,
        0.0,
    );
    assert_eq!(actions.load_level, Some(1));
    let actions = menu.update(
        SelectInput {
            confirm_axis: 1.0,
            confirm: true,
            ..Default::default()
        },
        0.0,
        0.0,
    );
    assert_eq!(actions.load_level, Some(1));
}

#[test]
fn opposite_taps_choose_left_and_icons_approach_the_selected_item() {
    let mut menu = LevelSelector::default();
    menu.open(3);
    assert_eq!(menu.icon_positions(), &[0.0, 400.0, 800.0]);
    menu.update(
        SelectInput {
            right: true,
            ..Default::default()
        },
        1.0,
        0.05,
    );
    assert_eq!(menu.icon_positions(), &[-200.0, 200.0, 600.0]);
    let actions = menu.update(
        SelectInput {
            left: true,
            right: true,
            confirm: true,
            ..Default::default()
        },
        1.0,
        1.0,
    );
    assert_eq!(actions.load_level, Some(0));
    assert_eq!(menu.icon_positions(), &[0.0, 400.0, 800.0]);
    menu.update(
        SelectInput {
            left: true,
            ..Default::default()
        },
        1.0,
        0.0,
    );
    assert_eq!(menu.selected_index(), Some(0));
    for _ in 0..4 {
        menu.update(
            SelectInput {
                right: true,
                ..Default::default()
            },
            1.0,
            0.0,
        );
    }
    assert_eq!(menu.selected_index(), Some(2));
}

#[test]
fn confirm_and_cancel_are_independent_and_cancel_uses_manager_time() {
    let mut menu = LevelSelector::default();
    menu.open(6);
    for (time, boot_out) in [(f32::NAN, false), (2.0, false), (2.0_f32.next_up(), true)] {
        let actions = menu.update(
            SelectInput {
                confirm: true,
                cancel: true,
                ..Default::default()
            },
            time,
            1.0,
        );
        assert_eq!(actions.load_level, Some(0));
        assert_eq!(actions.boot_out, boot_out);
    }
}

#[test]
fn reopening_centers_the_previous_selection_and_handles_an_empty_catalog() {
    let mut menu = LevelSelector::default();
    menu.open(3);
    for _ in 0..2 {
        menu.update(
            SelectInput {
                right: true,
                ..Default::default()
            },
            0.0,
            0.0,
        );
    }
    menu.close();
    assert_eq!(menu.selected_index(), None);
    assert!(menu.icon_positions().is_empty());
    let closed = menu.update(
        SelectInput {
            cancel: true,
            ..Default::default()
        },
        3.0,
        1.0,
    );
    assert!(!closed.boot_out);
    menu.open(0);
    let empty = menu.update(
        SelectInput {
            confirm: true,
            cancel: true,
            ..Default::default()
        },
        3.0,
        1.0,
    );
    assert_eq!(empty.load_level, None);
    assert!(empty.boot_out);
    menu.open(3);
    assert_eq!(menu.selected_index(), Some(2));
    assert_eq!(menu.icon_positions(), &[-800.0, -400.0, 0.0]);
    menu.open(2);
    assert_eq!(menu.selected_index(), Some(1));
    assert_eq!(menu.icon_positions(), &[-400.0, 0.0]);
}
