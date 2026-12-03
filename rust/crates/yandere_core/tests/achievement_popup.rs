use yandere_core::achievement_popup::{AchievementEntry, AchievementPopup};
use yandere_core::ddr::{
    LevelPoints, NotePosition,
    level_select::LevelSelector,
    playback::{AudioFrame, SongPlayback},
};
use yandere_core::{math::Vector3, prefs};

fn entry(key: &str, label: Option<&str>, icon: Option<u32>) -> AchievementEntry<u32> {
    AchievementEntry {
        key: key.to_owned(),
        label: label.map(str::to_owned),
        icon,
    }
}

#[test]
fn ddr_completion_drives_the_popup_via_the_existing_preferences() {
    prefs::reset();
    let mut popup = AchievementPopup::new(vec![
        entry("", None, None),
        entry("Dance", Some("Dance Machine"), Some(30)),
    ]);
    let points = LevelPoints {
        perfect: 10,
        great: 5,
        good: 3,
        ok: 2,
        early: 1,
        miss: -10,
    };
    let note = NotePosition {
        time: 1.0,
        local_y: 0.0,
    };
    let mut song = SongPlayback::new([vec![note], vec![], vec![], vec![]], points);
    let audio = AudioFrame {
        time: 1.0,
        length: 1.0,
        is_playing: false,
    };
    let end = song
        .tick([true, false, false, false], 0.0, audio, 0.0)
        .unwrap()
        .end
        .unwrap();
    end.into_results(&mut Some(1), &4, &mut LevelSelector::default());

    popup.update(0.75, 0.75);
    assert!(popup.visible().is_none());
    assert_eq!(prefs::get_int("a"), 1);
    popup.update(0.25, 0.25);
    let notice = popup.visible().unwrap();
    assert_eq!(
        (notice.index, notice.label, notice.icon),
        (1, "Dance Machine", Some(&30))
    );
    assert_eq!(prefs::get_int("a"), 0);
    assert_eq!(popup.position(), Vector3::new(637.0, -613.0, 0.0));

    // Opening moves even while the scaled clock is paused.
    popup.update(0.0, 0.05);
    assert_eq!(popup.position().y, -513.0);
    popup.update(0.0, 8.0);
    assert_eq!(popup.position().y, -413.0);
    // Five scaled seconds start the exit on the boundary. The next second of
    // unscaled motion finishes it, even with scaled time paused again.
    popup.update(5.0, 1.0);
    assert_eq!(popup.position().y, -513.0);
    assert!(popup.visible().is_some());
    popup.update(0.0, 1.0);
    assert_eq!(popup.position().y, -613.0);
    assert!(popup.visible().is_none());
}

#[test]
fn multiple_changes_need_another_signal_and_a_signal_during_display_survives() {
    prefs::reset();
    let mut popup = AchievementPopup::new(vec![
        entry("", None, None),
        entry("first", None, None),
        entry("second", Some("Second"), None),
    ]);
    prefs::set_int("first", 4);
    prefs::set_int("second", -2);
    prefs::set_int("a", 1);
    popup.update(3.0, 0.0);
    let first = popup.visible().unwrap();
    assert_eq!((first.index, first.label, first.icon), (1, "", None));
    popup.update(5.0, 0.0); // Still at the starting position, so this exits immediately.
    popup.update(1.0, 1.0);
    assert!(popup.visible().is_none());

    prefs::set_int("a", 1);
    popup.update(0.5, 0.5);
    assert!(popup.visible().is_none());
    popup.update(0.5, 0.5);
    assert_eq!(popup.visible().unwrap().index, 2);
    prefs::set_int("first", 0); // A decrease also counts.
    prefs::set_int("a", 1);
    popup.update(5.0, 0.0);
    assert!(popup.visible().is_none());
    assert_eq!(prefs::get_int("a"), 1);
    popup.update(1.0, 0.0);
    assert_eq!(popup.visible().unwrap().index, 1);
}

#[test]
fn startup_snapshots_saved_progress_and_reset_only_clears_the_snapshot() {
    prefs::reset();
    prefs::set_int("known", 7);
    let mut popup = AchievementPopup::new(vec![
        entry("reserved", None, None),
        entry("known", None, None),
    ]);
    prefs::set_int("reserved", 1);
    prefs::set_int("a", 1);
    popup.update(1.0, 0.0);
    assert!(popup.visible().is_none());
    assert_eq!(prefs::get_int("a"), 0);
    prefs::set_int("a", 2);
    popup.update(1.0, 0.0);
    assert_eq!(prefs::get_int("a"), 2);

    prefs::set_int("a", 1);
    popup.update(0.75, 0.0);
    let saved = prefs::snapshot();
    popup.reset_previous();
    assert_eq!(prefs::snapshot(), saved);
    popup.update(0.25, 0.0);
    assert_eq!(popup.visible().unwrap().index, 1);
    popup.update(4.75, 1.0);
    let position = popup.position();
    popup.reset_previous();
    assert!(popup.visible().is_some());
    assert_eq!(popup.position(), position);
    popup.update(0.25, 2.0);
    assert!(popup.visible().is_none());
}

#[test]
fn a_catalog_extending_past_index_99_resumes_the_scan_at_100() {
    prefs::reset();
    let mut popup = AchievementPopup::new(
        (0..103)
            .map(|i| entry(&i.to_string(), None, None))
            .collect(),
    );
    for key in ["1", "2", "100", "102"] {
        prefs::set_int(key, 1);
    }
    prefs::set_int("a", 1);
    popup.update(1.0, 0.0);
    assert_eq!(popup.visible().unwrap().index, 102);
    popup.update(5.0, 0.0);
    prefs::set_int("a", 1);
    popup.update(1.0, 0.0);
    assert_eq!(popup.visible().unwrap().index, 2);
}
