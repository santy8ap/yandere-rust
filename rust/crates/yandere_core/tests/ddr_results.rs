use yandere_core::ddr::level_select::{LevelSelector, SelectInput};
use yandere_core::ddr::playback::{AudioFrame, SongEnd, SongPlayback};
use yandere_core::ddr::results::{ContinueInput, ResultsActions};
use yandere_core::ddr::{LevelPoints, NotePosition};
use yandere_core::{globals::game_globals, prefs, small_types::GameState};

const POINTS: LevelPoints = LevelPoints {
    perfect: 20,
    great: 12,
    good: 8,
    ok: 3,
    miss: -15,
    early: -5,
};

fn key_down() -> ContinueInput {
    ContinueInput {
        any_key_down: true,
        mouse_held: [false; 3],
    }
}

#[test]
fn a_completed_f_rank_song_unlocks_immediately_and_can_exit_on_reveal() {
    prefs::reset();
    game_globals::set_profile(1);
    game_globals::set_debug(true);
    game_globals::set_profile(2);

    let note = NotePosition {
        time: 0.0,
        local_y: 0.0,
    };
    let mut playback = SongPlayback::new([vec![note], vec![], vec![], vec![]], POINTS);
    let audio = AudioFrame {
        time: 1.0,
        length: 1.0,
        is_playing: false,
    };
    let end = playback
        .tick([false; 4], 0.0, audio, 0.0)
        .unwrap()
        .end
        .unwrap();
    let SongEnd::Complete(card) = &end else {
        panic!("expected a completed song");
    };
    assert_eq!(card.score_text, "Score: 0");
    assert_eq!(card.rank, "F");
    let expected = card.clone();

    let mut selector = LevelSelector::default();
    selector.open(2);
    let mut loaded = Some("eligible");
    let mut results = end.into_results(&mut loaded, &"excluded", &mut selector);
    assert_eq!(results.outcome(), &SongEnd::Complete(expected));
    assert!(loaded.is_none());
    assert!(selector.icon_positions().is_empty());
    assert_eq!(prefs::get_int("Dance"), 1);
    assert_eq!(prefs::get_int("a"), 1);

    let mut reads = [40.0, 42.0].into_iter();
    assert_eq!(
        results.poll(|| reads.next().unwrap(), key_down()),
        ResultsActions {
            fade_continue: true,
            boot_out: true,
        }
    );
    assert_eq!(reads.next(), None);
    assert_eq!(results.poll(|| 43.0, key_down()), ResultsActions::default());
}

#[test]
fn duplicate_excluded_level_failure_and_debug_preserve_existing_unlocks() {
    let card = GameState::new().endcard(&[1], &POINTS);
    let catalog = [51, 82, 30, 44, 51, 66];
    for (end, index, debug) in [
        (SongEnd::Complete(card.clone()), 0, false),
        (SongEnd::Failed, 1, false),
        (SongEnd::Complete(card), 1, true),
    ] {
        prefs::reset();
        prefs::set_int("Dance", 7);
        prefs::set_int("a", 9);
        game_globals::set_profile(3);
        game_globals::set_debug(debug);
        let before = prefs::snapshot();
        let mut selector = LevelSelector::default();
        selector.open(catalog.len());
        for _ in 0..index {
            selector.update(
                SelectInput {
                    right: true,
                    ..Default::default()
                },
                0.0,
                1.0,
            );
        }
        assert_eq!(selector.selected_index(), Some(index));
        let mut loaded = Some(catalog[index]);
        end.into_results(&mut loaded, &catalog[4], &mut selector);
        assert!(loaded.is_none());
        assert!(selector.icon_positions().is_empty());
        assert_eq!(prefs::snapshot(), before);
    }
}

#[test]
fn failed_screen_discards_early_input_and_waits_for_a_key_with_all_mouse_buttons_up() {
    prefs::reset();
    let mut loaded = Some(1);
    let mut results = SongEnd::Failed.into_results(&mut loaded, &0, &mut LevelSelector::default());
    assert_eq!(results.outcome(), &SongEnd::Failed);
    assert_eq!(results.poll(|| 8.0, key_down()), ResultsActions::default());
    assert_eq!(
        results.poll(|| 10.0_f32.next_down(), key_down()),
        ResultsActions::default()
    );
    assert_eq!(
        results.poll(|| 10.0, ContinueInput::default()),
        ResultsActions {
            fade_continue: true,
            boot_out: false
        }
    );

    for button in 0..3 {
        let mut input = key_down();
        input.mouse_held[button] = true;
        assert_eq!(results.poll(|| 11.0, input), ResultsActions::default());
    }
    assert_eq!(
        results.poll(|| 12.0, ContinueInput::default()),
        ResultsActions::default()
    );
    assert_eq!(
        results.poll(|| 13.0, key_down()),
        ResultsActions {
            fade_continue: false,
            boot_out: true
        }
    );
    assert_eq!(results.poll(|| 14.0, key_down()), ResultsActions::default());
}
