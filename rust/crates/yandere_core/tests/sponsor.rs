use yandere_core::{
    math::Vector3,
    names::scene_names::NEW_TITLE_SCENE,
    sponsor::{
        SponsorConfig, SponsorPhase,
        layout::{SponsorLayout, SponsorSlot},
    },
};

#[test]
fn initial_fade_counts_toward_five_seconds_and_input_during_it_is_ignored() {
    let mut screen = SponsorConfig::default().start(|scale| assert_eq!(scale, 1.0));
    assert_eq!(screen.phase(), SponsorPhase::RevealFirst);
    assert_eq!(screen.panel_alphas(), [1.0, 0.0]);
    assert_eq!(screen.overlay_alpha(), 1.0);
    screen.update(0.5, true);
    assert_eq!(screen.phase(), SponsorPhase::FirstPanel);
    screen.update(4.25, false);
    assert_eq!(screen.panel_alphas(), [1.0, 0.0]);
    screen.update(0.25, false);
    assert_eq!(screen.panel_alphas(), [0.5, 0.0]);
    screen.update(0.25, false);
    assert_eq!(screen.phase(), SponsorPhase::ExitFade);
    assert_eq!(screen.update(0.999 / 2.0, true), None);
    assert_eq!(screen.overlay_alpha(), 0.999);
    assert_eq!(screen.update(0.00025, false), Some(NEW_TITLE_SCENE));
    assert_eq!(screen.overlay_alpha(), 1.0);
}

#[test]
fn second_panel_timer_restarts_after_the_first_and_includes_its_own_fade_in() {
    let mut screen = SponsorConfig {
        speed: 2.0,
        two_screens: true,
    }
    .start(|_| {});
    screen.update(0.5, false);
    screen.update(0.0, true);
    assert_eq!(screen.panel_alphas(), [1.0, 0.0]);
    screen.update(0.5, false);
    assert_eq!(screen.phase(), SponsorPhase::RevealSecond);
    screen.update(0.999 / 2.0, true);
    assert_eq!(screen.phase(), SponsorPhase::RevealSecond);
    screen.update(0.5 - 0.999 / 2.0, false);
    assert_eq!(screen.phase(), SponsorPhase::SecondPanel);
    screen.update(4.25, false);
    assert_eq!(screen.panel_alphas(), [0.0, 1.0]);
    screen.update(0.25, false);
    assert_eq!(screen.panel_alphas(), [0.0, 0.5]);
    screen.update(0.25, false);
    assert_eq!(screen.phase(), SponsorPhase::ExitFade);
    // The widget's color setter ignores an imperceptible final correction to white.
    assert_eq!(screen.update(0.999998 / 2.0, false), Some(NEW_TITLE_SCENE));
    assert_eq!(screen.overlay_alpha(), 0.999998);
}

#[test]
fn sparse_assets_update_their_own_slots_and_three_logos_overlap_as_in_the_binary() {
    let mut slots: [SponsorSlot<'_, str>; 6] = std::array::from_fn(|_| SponsorSlot {
        active: true,
        texture: Some("previous image"),
        label: "old",
        local_position: Vector3::new(11.0, 12.0, 13.0),
        ..Default::default()
    });
    for i in [1, 3, 5] {
        slots[i].logo = Some("new image");
    }
    slots[3].name = Some("third");
    let original = slots[0].local_position;
    let mut layout = SponsorLayout::default();
    assert_eq!(layout.apply(&mut slots), 3);
    assert_eq!(layout.height, 0.0);
    assert_eq!(layout.parent_position, Vector3::new(0.0, 0.0, 1.0));
    assert!(slots[0].active);
    assert_eq!(slots[0].local_position, original);
    assert_eq!(slots[1].local_position, Vector3::new(650.0, 0.0, 0.0));
    assert_eq!(slots[1].local_position, slots[3].local_position);
    assert_eq!(slots[3].label, "third");
    assert_eq!(slots[1].label, "");
    assert_eq!(slots[1].texture, Some("new image"));
    assert!(!slots[2].active);
    assert_eq!(slots[2].texture, Some("previous image"));
    assert_eq!(slots[2].label, "old");
    assert_eq!(slots[2].local_position, Vector3::ZERO);
    assert!(slots[5].active);
    assert_eq!(slots[5].local_position, original);
}

#[test]
fn two_rows_use_the_serialized_spacing_and_only_counts_five_to_eight_relayout_the_bottom() {
    let initial = Vector3::new(12.0, 13.0, 14.0);
    for count in 0..=9 {
        let mut slots: [SponsorSlot<'_, str>; 10] = std::array::from_fn(|i| SponsorSlot {
            logo: (i > 0 && i <= count).then_some("image"),
            local_position: initial,
            ..Default::default()
        });
        let mut layout = SponsorLayout::default();
        assert_eq!(layout.apply(&mut slots), count);
        if count < 5 {
            assert_eq!(layout.height, 0.0);
            continue;
        }
        assert_eq!(layout.parent_position, Vector3::new(0.0, 0.05, 1.0));
        for (slot, x) in slots[1..5].iter().zip([-975.0, -325.0, 325.0, 975.0]) {
            assert_eq!(slot.local_position, Vector3::new(x, 375.0, 0.0));
        }
        let xs: &[f32] = match count {
            5 => &[0.0],
            6 => &[-325.0, 325.0],
            7 => &[-650.0, 0.0, 650.0],
            8 => &[-975.0, -325.0, 325.0, 975.0],
            _ => &[],
        };
        for (slot, x) in slots[5..].iter().zip(xs) {
            assert_eq!(slot.local_position, Vector3::new(*x, -375.0, 0.0));
        }
        assert!(
            slots[5 + xs.len()..]
                .iter()
                .all(|slot| slot.local_position == initial)
        );
    }
}
