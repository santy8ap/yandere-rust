use yandere_core::ddr::{LevelPoints, NotePosition, rate_press};
use yandere_core::enums::DDRFinishStatus;
use yandere_core::enums::DDRRating::{Early, Good, Great, Miss, Ok, Perfect};
use yandere_core::small_types::GameState;

fn note(time: f32, local_y: f32) -> NotePosition {
    NotePosition { time, local_y }
}

#[test]
fn rating_changes_at_each_signed_distance_boundary() {
    let track = [note(1.0, 0.0)];
    for (boundary, below, at) in [
        (-130.0_f32, Miss, Ok),
        (-30.0, Ok, Perfect),
        (30.0, Perfect, Great),
        (50.0, Great, Good),
        (65.0, Good, Ok),
        (75.0, Ok, Early),
        (130.0, Early, Miss),
    ] {
        assert_eq!(
            rate_press(boundary.next_down(), &track),
            Some(below),
            "below {boundary}"
        );
        assert_eq!(rate_press(boundary, &track), Some(at), "at {boundary}");
    }
    for distance in [f32::NEG_INFINITY, f32::INFINITY, f32::NAN] {
        assert_eq!(rate_press(distance, &track), Some(Miss));
    }
}

#[test]
fn press_uses_the_earliest_note_and_its_local_y() {
    assert_eq!(rate_press(300.0, &[]), None);
    let track = [
        note(1.0, 300.0),
        note(1.0_f32.next_down(), 220.0),
        note(9.0, 260.0),
    ];
    assert_eq!(rate_press(300.0, &track), Some(Early));
    assert_eq!(rate_press(180.0, &track), Some(Ok));
}

#[test]
fn nan_timestamp_precedes_even_negative_infinity() {
    let track = [note(f32::NEG_INFINITY, 200.0), note(f32::NAN, 0.0)];
    assert_eq!(rate_press(0.0, &track), Some(Perfect));
}

const POINTS: LevelPoints = LevelPoints {
    perfect: 20,
    great: 12,
    good: 8,
    ok: 3,
    early: -5,
    miss: -120,
};

#[test]
fn each_rating_applies_its_level_points_to_score_and_health() {
    let mut initial = GameState {
        score: 40,
        health: 95.5,
        combo: 3,
        longest_combo: 7,
        finish_status: DDRFinishStatus::Failed,
        ..GameState::new()
    };
    initial.ratings.insert(Great, 4);

    for (rating, score, health) in [
        (Perfect, 60, 115.5),
        (Great, 52, 107.5),
        (Good, 48, 103.5),
        (Ok, 43, 98.5),
        (Early, 35, 90.5),
        (Miss, 40, -24.5),
    ] {
        let mut state = initial.clone();
        state.assign_points(rating, &POINTS);
        assert_eq!(
            state,
            GameState {
                score,
                health,
                ..initial.clone()
            },
            "{rating:?}"
        );
    }
}

#[test]
fn score_wraps_and_health_adds_the_delta_in_single_precision() {
    let points = LevelPoints {
        perfect: 16_777_217,
        ..POINTS
    };
    let mut state = GameState {
        score: i32::MAX - 16_777_216,
        health: -16_777_216.0,
        ..GameState::new()
    };

    state.assign_points(Perfect, &points);
    assert_eq!(state.score, i32::MIN);
    assert_eq!(state.health, 0.0);
}

#[test]
fn simultaneous_presses_update_the_streak_in_lane_order() {
    let mut state = GameState {
        combo: 2,
        longest_combo: 2,
        ..GameState::new()
    };
    state.ratings.remove(&Great);
    let mut tracks = [
        vec![note(2.0, 100.0), note(1.0, 40.0), note(1.5, 100.0)],
        vec![note(1.0, 60.0)],
        vec![note(1.0, 20.0)],
        vec![note(1.0, 30.0)],
    ];

    let frame = state.judge_frame(&mut tracks, [true; 4], 100.0, 0.0, &POINTS);
    assert_eq!(
        frame.presses,
        [Some(Good), Some(Great), Some(Early), Some(Ok)]
    );
    assert_eq!(frame.expired_track, None);
    assert_eq!(
        tracks,
        [
            vec![note(2.0, 100.0), note(1.5, 100.0)],
            vec![],
            vec![],
            vec![]
        ]
    );
    assert_eq!((state.combo, state.longest_combo), (1, 4));
    assert_eq!((state.score, state.health), (18, 118.0));
    for rating in [Good, Great, Early, Ok] {
        assert_eq!(state.ratings[&rating], 1);
    }
}

#[test]
fn manual_miss_leaves_the_note_for_another_press_and_expiry() {
    let mut state = GameState {
        combo: -3,
        longest_combo: -1,
        ..GameState::new()
    };
    let mut tracks = [
        vec![note(2.0, -200.0)],
        vec![note(1.0, 0.0)],
        vec![],
        vec![],
    ];
    let initial_tracks = tracks.clone();
    let frame = state.judge_frame(&mut tracks, [true, false, false, true], 0.0, 0.0, &POINTS);
    assert_eq!(frame.presses, [Some(Miss), None, None, None]);
    assert_eq!(frame.expired_track, None);
    assert_eq!(tracks, initial_tracks);
    assert_eq!((state.combo, state.longest_combo), (0, -1));
    assert_eq!(state.health, -20.0);

    let frame = state.judge_frame(&mut tracks, [true; 4], 0.0, 3.0, &POINTS);
    assert_eq!(frame.presses, [Some(Miss), Some(Perfect), None, None]);
    assert_eq!(frame.expired_track, Some(0));
    assert!(tracks.iter().all(Vec::is_empty));
    assert_eq!((state.combo, state.longest_combo), (0, 1));
    assert_eq!((state.score, state.health), (20, -240.0));
    assert_eq!(state.ratings[&Miss], 2);
    assert_eq!(state.ratings[&Perfect], 1);
}

#[test]
fn failed_frames_ignore_presses_but_expire_one_note_in_the_first_overdue_lane() {
    let mut state = GameState {
        combo: 4,
        longest_combo: 4,
        finish_status: DDRFinishStatus::Failed,
        ..GameState::new()
    };
    let ratings = state.ratings.clone();
    let mut tracks = [
        vec![],
        vec![note(-1.0, 0.0), note(f32::NAN, 0.0)],
        vec![note(-2.0, 0.0)],
        vec![],
    ];
    for (lane, health) in [
        (Some(1), -20.0),
        (Some(1), -140.0),
        (Some(2), -260.0),
        (None, -260.0),
    ] {
        let frame = state.judge_frame(&mut tracks, [true; 4], 0.0, 0.0, &POINTS);
        assert_eq!(frame.presses, [None; 4]);
        assert_eq!(frame.expired_track, lane);
        assert_eq!((state.combo, state.longest_combo), (0, 4));
        assert_eq!((state.score, state.health), (0, health));
        assert_eq!(state.ratings, ratings);
        assert_eq!(state.finish_status, DDRFinishStatus::Failed);
    }
    assert!(tracks.iter().all(Vec::is_empty));
}

#[test]
fn successful_press_wraps_counters_and_expiry_starts_past_the_deadline() {
    let mut state = GameState {
        combo: i32::MAX,
        longest_combo: i32::MAX,
        ..GameState::new()
    };
    state.ratings.insert(Perfect, i32::MAX);
    let mut tracks = [vec![note(1.0, 0.0)], vec![], vec![], vec![note(0.0, 0.0)]];
    let frame = state.judge_frame(&mut tracks, [true, false, false, false], 0.0, 0.05, &POINTS);
    assert_eq!(frame.expired_track, None);
    assert_eq!((state.combo, state.longest_combo), (i32::MIN, i32::MAX));
    assert_eq!(state.ratings[&Perfect], i32::MIN);

    let frame = state.judge_frame(&mut tracks, [false; 4], 0.0, 0.05_f32.next_up(), &POINTS);
    assert_eq!(frame.expired_track, Some(3));
    assert!(tracks.iter().all(Vec::is_empty));
}

#[test]
fn endcard_ranks_include_each_threshold() {
    let counts = [2, 0, 1, 2];
    for (score, rank) in [
        (29, "F"),
        (30, "D"),
        (49, "D"),
        (50, "C"),
        (74, "C"),
        (75, "B"),
        (79, "B"),
        (80, "A"),
        (94, "A"),
        (95, "S"),
        (99, "S"),
        (100, "S+"),
    ] {
        let state = GameState {
            score,
            ..GameState::new()
        };
        assert_eq!(state.endcard(&counts, &POINTS).rank, rank, "score {score}");
    }
}

#[test]
fn endcard_formats_the_score_and_longest_combo_and_interpolates_the_rank_color() {
    use yandere_core::math::Color;

    let state = GameState {
        score: 75,
        combo: 2,
        longest_combo: 11,
        ..GameState::new()
    };
    let card = state.endcard(&[5], &POINTS);
    assert_eq!(card.score_text, "Score: 75");
    assert_eq!(card.longest_combo_text, "Biggest combo: 11");
    assert_eq!(card.rank_color, Color::rgb(0.25, 0.75, 0.0));
}

#[test]
fn empty_endcard_clamps_infinities_and_preserves_nan_in_all_channels() {
    use yandere_core::math::Color;

    for (score, rank, color) in [
        (-1, "F", Color::rgb(1.0, 0.0, 0.0)),
        (1, "S+", Color::rgb(0.0, 1.0, 0.0)),
    ] {
        let state = GameState {
            score,
            ..GameState::new()
        };
        let card = state.endcard(&[], &POINTS);
        assert_eq!((card.rank, card.rank_color), (rank, color));
    }

    let card = GameState::new().endcard(&[], &POINTS);
    assert_eq!(card.rank, "F");
    let Color { r, g, b, a } = card.rank_color;
    assert!([r, g, b, a].into_iter().all(f32::is_nan));
}

#[test]
fn endcard_wraps_maximum_score_and_rounds_operands_to_single_precision() {
    for (counts, perfect, score, rank) in [
        (&[i32::MAX as usize, i32::MAX as usize, 7][..], 20, 50, "C"),
        (&[2][..], i32::MAX, -1, "C"),
        (&[1][..], 16_777_217, 16_777_216, "S+"),
        (&[1][..], 671_145, 671_145, "S+"),
    ] {
        let points = LevelPoints { perfect, ..POINTS };
        let state = GameState {
            score,
            ..GameState::new()
        };
        assert_eq!(state.endcard(counts, &points).rank, rank, "{counts:?}");
    }
}
