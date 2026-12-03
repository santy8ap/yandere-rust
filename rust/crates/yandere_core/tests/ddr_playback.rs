use yandere_core::ddr::playback::{AudioFrame, SongEnd, SongPlayback, SongPreroll};
use yandere_core::ddr::{LevelPoints, NotePosition};
use yandere_core::enums::DDRFinishStatus;
use yandere_core::enums::DDRRating::{Great, Perfect};

const POINTS: LevelPoints = LevelPoints {
    perfect: 20,
    great: 12,
    good: 8,
    ok: 3,
    miss: -15,
    early: -5,
};

fn audio(time: f32, is_playing: bool) -> AudioFrame {
    AudioFrame {
        time,
        length: 2.0,
        is_playing,
    }
}

#[test]
fn stopped_frame_scores_its_hits_and_builds_one_endcard_from_the_original_tracks() {
    let tracks = [
        vec![NotePosition {
            time: 0.0,
            local_y: 50.0,
        }],
        vec![NotePosition {
            time: 1.0,
            local_y: 10.0,
        }],
        vec![],
        vec![NotePosition {
            time: 2.0,
            local_y: 50.0,
        }],
    ];
    let mut song = SongPlayback::new(tracks, POINTS);
    let first = song
        .tick([true, false, false, false], 50.0, audio(0.0, true), 1.0)
        .unwrap();
    assert_eq!(first.judgements.presses, [Some(Perfect), None, None, None]);
    assert_eq!(song.state.health, 100.0);
    assert_eq!(first.pitch, 1.0);
    assert!(first.end.is_none());

    song.state.health = 0.25;
    let stopped = song
        .tick([false, true, false, false], 50.0, audio(1.0, false), 13.0)
        .unwrap();
    assert_eq!(stopped.judgements.presses, [None, Some(Great), None, None]);
    assert_eq!(song.state.health, 0.0);
    assert_eq!(stopped.pitch, 1.0);
    assert!(!stopped.seek_to_end);
    let Some(SongEnd::Complete(card)) = stopped.end else {
        panic!("audio stopped on the same frame health reached zero");
    };
    assert_eq!(card.score_text, "Score: 32");
    assert_eq!(card.longest_combo_text, "Biggest combo: 2");
    assert_eq!(card.rank, "C"); // 32 of 60 possible points.

    let state = song.state.clone();
    let tracks = song.tracks.clone();
    assert!(song.tick([true; 4], 50.0, audio(2.0, true), 1.0).is_none());
    assert_eq!(song.state, state);
    assert_eq!(song.tracks, tracks);
}

#[test]
fn reaching_clip_length_waits_for_audio_stop_even_if_the_clock_moves_back() {
    let mut song = SongPlayback::new(Default::default(), POINTS);
    song.state.health = 0.5;
    for time in [2.0, 0.0] {
        let frame = song.tick([false; 4], 0.0, audio(time, true), 1.0).unwrap();
        assert_eq!(song.state.health, 0.0);
        assert_eq!(song.state.finish_status, DDRFinishStatus::Complete);
        assert_eq!(frame.pitch, 1.0);
        assert!(!frame.seek_to_end);
        assert!(frame.end.is_none());
    }
    let stopped = song.tick([false; 4], 0.0, audio(0.0, false), 0.0).unwrap();
    assert!(matches!(stopped.end, Some(SongEnd::Complete(_))));
}

#[test]
fn failure_ramp_survives_healing_from_expiry_and_seeks_once_at_zero() {
    let mut song = SongPlayback::new(
        [
            vec![],
            vec![],
            vec![NotePosition {
                time: 1.0,
                local_y: 0.0,
            }],
            vec![],
        ],
        LevelPoints { miss: 12, ..POINTS },
    );
    song.state.health = 0.25;
    let first = song.tick([false; 4], 0.0, audio(0.0, true), 0.5).unwrap();
    assert_eq!(song.state.health, 0.0);
    assert_eq!(song.state.finish_status, DDRFinishStatus::Failed);
    assert_eq!(first.pitch, 0.9);
    assert!(!first.seek_to_end);
    assert!(first.end.is_none());

    let recovered = song.tick([true; 4], 0.0, audio(2.0, true), 1.0).unwrap();
    assert_eq!(recovered.judgements.presses, [None; 4]);
    assert_eq!(recovered.judgements.expired_track, Some(2));
    assert!(song.tracks[2].is_empty());
    assert_eq!(song.state.health, 11.0);
    assert_eq!(recovered.pitch, 0.7);
    assert!(recovered.end.is_none());

    let seek = song.tick([false; 4], 0.0, audio(2.0, true), 4.0).unwrap();
    assert_eq!(seek.pitch, 0.0);
    assert!(seek.seek_to_end);
    assert!(seek.end.is_none());
    let waiting = song.tick([false; 4], 0.0, audio(2.0, true), 0.5).unwrap();
    assert_eq!(waiting.pitch, 0.0);
    assert!(!waiting.seek_to_end);
    assert!(waiting.end.is_none());
    let stopped = song.tick([false; 4], 0.0, audio(2.0, false), 0.0).unwrap();
    assert!(matches!(stopped.end, Some(SongEnd::Failed)));
    assert!(song.tick([false; 4], 0.0, audio(2.0, false), 0.0).is_none());
}

#[test]
fn failure_ends_only_after_a_frame_with_pitch_strictly_below_the_threshold() {
    let mut song = SongPlayback::new(Default::default(), POINTS);
    song.state.health = 1.0;
    // These steps land exactly on the threshold using single-precision arithmetic.
    for (delta, expected_pitch) in [(4.921875, 0.015625), (0.028125, 0.01), (0.0, 0.01)] {
        let frame = song.tick([false; 4], 0.0, audio(0.0, true), delta).unwrap();
        assert_eq!(frame.pitch, expected_pitch);
        assert!(frame.end.is_none());
    }
    let crossing = song.tick([false; 4], 0.0, audio(0.0, true), 0.025).unwrap();
    assert!(crossing.pitch > 0.0 && crossing.pitch < 0.01);
    assert!(!crossing.seek_to_end);
    assert!(crossing.end.is_none());
    let finished = song.tick([false; 4], 0.0, audio(0.0, true), 1.0).unwrap();
    assert!(matches!(finished.end, Some(SongEnd::Failed)));
    assert!(!finished.seek_to_end);
}

#[test]
fn first_poll_arms_an_absolute_deadline_that_can_expire_while_scaled_time_is_paused() {
    let mut preroll = SongPreroll::new(Default::default(), POINTS, 2.0);
    preroll.update([false; 4], 0.0, 0.0, 1.0).unwrap();
    let start = 8.0_f32;
    let deadline = start + 0.2;
    let before = f32::from_bits(deadline.to_bits() - 1);
    assert!(preroll.poll_start(|| start, 0.0).is_none());
    assert!(preroll.poll_start(|| before, 0.0).is_none());
    let started = preroll.poll_start(|| deadline, 0.0).unwrap();
    assert_eq!(started.playback.state.health, 99.0);
    assert_eq!(started.pitch, 1.0);
    assert!(!started.seek_to_end);
}

#[test]
fn deadline_can_pass_between_the_two_clock_reads_of_the_first_poll() {
    let mut preroll = SongPreroll::new(Default::default(), POINTS, 2.0);
    let mut reads = [10.0, 10.25].into_iter();
    assert!(preroll.poll_start(|| reads.next().unwrap(), 0.0).is_some());
    assert!(
        preroll
            .poll_start(|| panic!("already started"), 0.0)
            .is_none()
    );
    assert!(preroll.update([true; 4], 0.0, 5.0, 5.0).is_none());
    assert!(preroll.state().is_none());
    assert!(preroll.tracks_mut().is_none());
}

#[test]
fn start_preserves_boundary_frame_hits_expiry_health_and_original_note_counts() {
    let note = |time, local_y| NotePosition { time, local_y };
    let tracks = [
        vec![note(0.0, -100.0)],
        vec![note(1.0, 0.0)],
        vec![note(-1.0, 10.0)],
        vec![],
    ];
    let mut preroll = SongPreroll::new(tracks, POINTS, 2.0);
    assert!(preroll.poll_start(|| 1.0, 0.0).is_none());
    preroll.tracks_mut().unwrap()[0][0].local_y = 50.0;
    let judged = preroll
        .update([true, false, false, false], 50.0, 10.0, 8.0)
        .unwrap();
    assert_eq!(judged.presses, [Some(Perfect), None, None, None]);
    assert_eq!(judged.expired_track, Some(1));
    let state = preroll.state().unwrap().clone();
    assert_eq!(state.health, 97.0);

    let mut song = preroll.poll_start(|| 1.25, 8.0).unwrap().playback;
    assert_eq!(song.state, state);
    assert_eq!(
        song.tracks,
        [vec![], vec![], vec![note(-1.0, 10.0)], vec![]]
    );
    let stopped = song
        .tick([false, false, true, false], 50.0, audio(0.0, false), 0.0)
        .unwrap();
    assert_eq!(stopped.judgements.presses, [None, None, Some(Great), None]);
    let Some(SongEnd::Complete(card)) = stopped.end else {
        panic!("expected a completed song");
    };
    assert_eq!(card.score_text, "Score: 32");
    assert_eq!(card.rank, "C"); // 32 of the original 60 points.
    assert_eq!(card.longest_combo_text, "Biggest combo: 1");
}

#[test]
fn start_checks_depleted_health_at_clip_time_zero_and_applies_the_first_pitch_step() {
    for (delta, expected_pitch, seek) in [(0.5, 0.9, false), (7.0, 0.0, true)] {
        let mut preroll = SongPreroll::new(Default::default(), POINTS, 2.0);
        assert!(preroll.poll_start(|| 1.0, 0.0).is_none());
        preroll.update([false; 4], 0.0, 10.0, 110.0).unwrap();
        let state = preroll.state().unwrap();
        assert_eq!(state.health, 0.0);
        assert_eq!(state.finish_status, DDRFinishStatus::Complete);
        let mut started = preroll.poll_start(|| 1.25, delta).unwrap();
        assert_eq!(
            started.playback.state.finish_status,
            DDRFinishStatus::Failed
        );
        assert_eq!(started.pitch, expected_pitch);
        assert_eq!(started.seek_to_end, seek);
        let next = started
            .playback
            .tick([false; 4], 0.0, audio(0.0, true), 0.0)
            .unwrap();
        assert_eq!(next.pitch, expected_pitch);
        assert!(!next.seek_to_end);
        assert_eq!(next.end, seek.then_some(SongEnd::Failed));
    }
}

#[test]
fn start_waits_for_audio_stop_when_zero_is_outside_the_selected_clip() {
    for length in [0.0, f32::NAN] {
        let mut preroll = SongPreroll::new(Default::default(), POINTS, length);
        preroll.update([false; 4], 0.0, 0.0, 110.0).unwrap();
        assert!(preroll.poll_start(|| 1.0, 0.0).is_none());
        let mut started = preroll.poll_start(|| 1.25, 1.0).unwrap();
        assert_eq!(
            started.playback.state.finish_status,
            DDRFinishStatus::Complete
        );
        assert_eq!(started.pitch, 1.0);
        assert!(!started.seek_to_end);
        let frame = started
            .playback
            .tick([false; 4], 0.0, audio(0.0, true), 1.0)
            .unwrap();
        assert_eq!(frame.pitch, 1.0);
        assert!(frame.end.is_none());
        let stopped = started
            .playback
            .tick([false; 4], 0.0, audio(0.0, false), 0.0)
            .unwrap();
        assert!(matches!(stopped.end, Some(SongEnd::Complete(_))));
    }
}
