use yandere_core::club_activity::{
    ActivityActor::{Player, Student},
    ActivityAnimation::{PlayerIdle, SocialSit, StudentActivity},
    ActivityDestination::{self, ActivitySpot, CurrentDestination, StudentClubSpot},
    ClubActivityEffect::*,
    ClubActivityInput,
};
use yandere_core::club_manager::{ClubManager, ClubStudent, ClubUpdateInput};
use yandere_core::enums::ClubType;
use yandere_core::globals::{game_globals, student_globals};
use yandere_core::math::Vector3;
use yandere_core::prefs;

fn scene(club: ClubType, ids: &[usize]) -> (ClubManager, ClubActivityInput) {
    let manager = ClubManager {
        club,
        ..Default::default()
    };
    let mut input = ClubActivityInput {
        participants: ids.to_vec(),
        ..Default::default()
    };
    for &id in ids {
        input.world.students.insert(id, ClubStudent::default());
    }
    (manager, input)
}

#[test]
fn ordinary_activities_exclude_missing_dead_and_tranquil_students() {
    for club in [
        ClubType::Cooking,
        ClubType::Drama,
        ClubType::Art,
        ClubType::LightMusic,
        ClubType::MartialArts,
        ClubType::Photography,
        ClubType::Science,
        ClubType::Sports,
        ClubType::Gardening,
        ClubType::Gaming,
        ClubType::Newspaper,
    ] {
        let (mut manager, mut input) = scene(club, &[100, 101, 102, 103]);
        input.world.students.remove(&100);
        input.world.students.get_mut(&101).unwrap().alive = false;
        input.tranquil_students.insert(102);
        let effects = manager.club_activity(&input);
        let placed_students: Vec<_> = effects
            .iter()
            .filter_map(|effect| match effect {
                Place(Student(id), _) => Some(*id),
                _ => None,
            })
            .collect();
        assert_eq!(placed_students, vec![103], "{club:?}");
        assert!(effects.contains(&SetClubActivity(Student(103), club != ClubType::LightMusic)));
        assert!(effects.ends_with(&[
            HideActivityHud,
            SetClubActivity(Player, true),
            SyncTransforms,
        ]));
    }
}

#[test]
fn skipped_members_keep_the_original_activity_and_screen_slots() {
    for club in [
        ClubType::Cooking,
        ClubType::Art,
        ClubType::MartialArts,
        ClubType::Science,
    ] {
        let (mut manager, mut input) = scene(club, &[100, 101, 102]);
        input.world.students.remove(&100);
        input.tranquil_students.insert(101);
        let effects = manager.club_activity(&input);
        assert!(effects.contains(&Place(Student(102), ActivitySpot { club, slot: 2 })));
    }
    let (mut manager, mut input) = scene(ClubType::Gaming, &[100, 101, 102]);
    input.world.students.remove(&100);
    input.tranquil_students.insert(101);
    let effects = manager.club_activity(&input);
    let screens: Vec<_> = effects
        .iter()
        .filter_map(|effect| match effect {
            ShowGameScreen(slot) => Some(*slot),
            _ => None,
        })
        .collect();
    assert_eq!(screens, vec![2, 6]);
    assert!(effects.contains(&Place(Player, ActivityDestination::ComputerChair(1))));
}

#[test]
fn cooking_repositions_eighties_student_twelve_even_when_ineligible_to_participate() {
    let (mut manager, mut input) = scene(ClubType::Cooking, &[12]);
    manager.eighties = true;
    input.world.students.get_mut(&12).unwrap().alive = false;
    input.tranquil_students.insert(12);
    let effects = manager.club_activity(&input);
    assert!(effects.contains(&Place(
        Student(12),
        ActivityDestination::Position(Vector3::new(72.0, 0.0, 141.5)),
    )));
    assert!(!effects.contains(&SetClubActivity(Student(12), true)));
    assert!(effects.contains(&Place(
        Player,
        ActivitySpot {
            club: ClubType::Cooking,
            slot: 6,
        },
    )));
}

#[test]
fn memorial_drama_preserves_actor_positions_and_changes_vantage_before_camera_selection() {
    let (mut manager, mut input) = scene(ClubType::Drama, &[26]);
    input.memorial_active = true;
    input.global_eighties = true;
    input.global_week = 4;
    let preparation = manager.prepare_club_activity(input.memorial_active);
    let effects = manager.club_activity(&input);
    assert!(!effects.iter().any(|effect| matches!(effect, Place(_, _))));
    assert!(
        !effects
            .iter()
            .any(|effect| matches!(effect, SetCameraPosition(_)))
    );
    assert!(preparation.contains(&SetDramaPhaseAndUpdate(1)));
    assert!(effects.contains(&SetRoutine(26, true)));
    let vantage = preparation
        .iter()
        .position(|effect| *effect == SetDramaVantagePosition(Vector3::new(-5.8, 2.9, 22.2)))
        .unwrap();
    let camera = preparation
        .iter()
        .position(|effect| *effect == SetCameraToClubVantage(ClubType::Drama))
        .unwrap();
    assert!(vantage < camera);
}

#[test]
fn drama_week_four_uses_global_calendar_and_mode_independently_of_student_manager() {
    let (mut manager, mut input) = scene(ClubType::Drama, &[26]);
    manager.eighties = false;
    input.world.eighties = false;
    input.world.week = 1;
    input.global_eighties = true;
    input.global_week = 4;
    let effects = manager.club_activity(&input);
    assert!(effects.contains(&SetCameraPosition(Vector3::new(20.0, 4.0, 65.0))));
    assert!(effects.contains(&Place(
        Player,
        ActivityDestination::Pose {
            position: Vector3::new(24.5, 0.0, 72.0),
            euler: Vector3::new(0.0, 90.0, 0.0),
        },
    )));
    input.world.week = 4;
    input.global_week = 1;
    let effects = manager.club_activity(&input);
    assert!(
        !effects
            .iter()
            .any(|effect| matches!(effect, SetCameraPosition(_)))
    );
    assert!(effects.contains(&Place(
        Player,
        ActivityDestination::Pose {
            position: Vector3::new(42.0, 1.3775, 72.0),
            euler: Vector3::new(0.0, -90.0, 0.0),
        },
    )));
    input.global_week = 4;
    input.global_eighties = false;
    manager.eighties = true;
    input.world.eighties = true;
    let effects = manager.club_activity(&input);
    assert!(
        !effects
            .iter()
            .any(|effect| matches!(effect, SetCameraPosition(_)))
    );
}

#[test]
fn occult_hides_dead_members_but_counts_eligible_cultists_and_preserves_the_count() {
    prefs::reset();
    game_globals::set_profile(1);
    let (mut manager, mut input) = scene(ClubType::Occult, &[31, 32, 33, 34, 35]);
    manager.club_id_lists[ClubType::Occult as usize] = vec![0, 31, 32, 33, 34, 35];
    manager.leader_ashamed = true;
    input.world.students.get_mut(&32).unwrap().alive = false;
    input.tranquil_students.insert(33);
    input.world.students.remove(&34);
    input.world.yandere_club = ClubType::Occult;
    input.world.tranq_victim_club = ClubType::Occult;
    input.world.tranq_victim_id = 33;
    student_globals::set_student_expelled(35, true);
    let effects = manager.club_activity(&input);
    let hidden: Vec<_> = effects
        .iter()
        .filter_map(|effect| match effect {
            HideStudent(id) => Some(*id),
            _ => None,
        })
        .collect();
    assert_eq!(hidden, vec![31, 32, 35]);
    let cultists: Vec<_> = effects
        .iter()
        .filter_map(|effect| match effect {
            ShowCultist(index) => Some(*index),
            _ => None,
        })
        .collect();
    assert_eq!(cultists, vec![2, 1]);
    assert_eq!(manager.club_members, 2);
    assert!(manager.leader_ashamed);
    assert!(!effects.contains(&DisablePlayerMovement));
    assert!(effects.contains(&StartOccultAmbience));
    assert!(effects.ends_with(&[
        HideActivityHud,
        SetClubActivity(Player, true),
        SyncTransforms,
    ]));
}

#[test]
fn delinquents_leave_even_when_tranquil_but_dead_students_stay() {
    let (mut manager, mut input) = scene(ClubType::Delinquent, &[76, 77, 78]);
    input.tranquil_students.insert(76);
    input.world.students.get_mut(&77).unwrap().alive = false;
    input.world.students.remove(&78);
    let effects = manager.club_activity(&input);
    let departures: Vec<_> = effects
        .iter()
        .filter_map(|effect| match effect {
            SendStudentToExit(id) => Some(*id),
            _ => None,
        })
        .collect();
    assert_eq!(departures, vec![76]);
    assert!(effects.contains(&SetStopped(76, false)));
    assert!(!effects.contains(&DisablePlayerMovement));
    assert!(
        !effects
            .iter()
            .any(|effect| matches!(effect, SetRoutine(_, _)))
    );
}

#[test]
fn science_uses_separate_mode_flags_for_placement_and_student_clubwear() {
    let (mut manager, mut input) = scene(ClubType::Science, &[61]);
    for manager_eighties in [false, true] {
        for student_manager_eighties in [false, true] {
            manager.eighties = manager_eighties;
            input.world.eighties = student_manager_eighties;
            let effects = manager.club_activity(&input);
            assert_eq!(
                effects.contains(&RandomizeClubAnimation(61)),
                manager_eighties
            );
            assert_eq!(
                effects.contains(&Place(Student(61), StudentClubSpot(61))),
                manager_eighties,
            );
            assert_eq!(
                effects.contains(&ChangeClubwear(Student(61))),
                !student_manager_eighties,
            );
            assert_eq!(effects.contains(&ChangeClubwear(Player)), !manager_eighties);
        }
    }
    manager.eighties = false;
    input.world.eighties = false;
    input.students_in_clubwear.insert(61);
    input.player_in_clubwear = true;
    let effects = manager.club_activity(&input);
    assert!(
        !effects
            .iter()
            .any(|effect| matches!(effect, ChangeClubwear(_)))
    );
}

#[test]
fn musicians_keep_practice_music_and_use_their_instrument_animation() {
    let (mut manager, input) = scene(ClubType::LightMusic, &[51, 52, 53, 54, 55]);
    let preparation = manager.prepare_club_activity(input.memorial_active);
    let effects = manager.club_activity(&input);
    assert!(!preparation.contains(&DisablePracticeMusic));
    let clips: Vec<_> = effects
        .iter()
        .filter_map(|effect| match effect {
            SetStudentClubAnimation(id, clip) => Some((*id, *clip)),
            _ => None,
        })
        .collect();
    assert_eq!(
        clips,
        vec![
            (52, "f02_guitarPlayA_00"),
            (53, "f02_guitarPlayB_00"),
            (54, "f02_drumsPlay_00"),
            (55, "f02_keysPlay_00"),
        ]
    );
    for id in 51..=55 {
        assert!(effects.contains(&PlayMusicalInstrument(id)));
        assert!(effects.contains(&SetClubActivity(Student(id), false)));
        assert!(effects.contains(&SetStopped(id, false)));
    }
}

#[test]
fn participant_snapshot_observes_deaths_caused_by_stopping_students() {
    let (mut manager, mut input) = scene(ClubType::Cooking, &[21, 22]);
    let preparation = manager.prepare_club_activity(input.memorial_active);
    assert!(preparation.contains(&DisablePracticeMusic));
    // StopMoving can call BecomeRagdoll before ClubActivity reads Alive.
    // Apply that observed side effect before constructing the participant snapshot.
    for effect in preparation {
        if effect == StopStudents {
            input.world.students.get_mut(&21).unwrap().alive = false;
        }
    }
    let effects = manager.club_activity(&input);
    assert!(!effects.contains(&SetClubActivity(Student(21), true)));
    assert!(!effects.contains(&Place(
        Student(21),
        ActivitySpot {
            club: ClubType::Cooking,
            slot: 0,
        },
    )));
    assert!(effects.contains(&Place(
        Student(22),
        ActivitySpot {
            club: ClubType::Cooking,
            slot: 1,
        },
    )));
}

#[test]
fn setup_preserves_attendance_until_the_window_opens() {
    let (mut manager, input) = scene(ClubType::MartialArts, &[46]);
    manager.phase = 1;
    manager.club_phase = 1;
    manager.timer = 0.75;
    manager.activities_attended = 3;
    manager.performing_activity = false;
    let effects = manager.club_activity(&input);
    assert_eq!(manager.phase, 1);
    assert_eq!(manager.club_phase, 1);
    assert_eq!(manager.timer, 0.75);
    assert_eq!(manager.activities_attended, 3);
    assert!(!manager.performing_activity);
    assert!(effects.contains(&PlayAnimation(Student(46), StudentActivity)));
    assert!(effects.contains(&SetRoutine(46, false)));
    assert!(!effects.contains(&SetTalking(Student(46), false)));
}

#[test]
fn activity_update_emits_entry_quote_and_closing_signals_at_their_original_thresholds() {
    let (mut manager, input) = scene(ClubType::MartialArts, &[46, 47, 48]);
    manager.club_activity(&input);
    let mut frame = ClubUpdateInput {
        delta_time: 1.0,
        window_scale: 1.0,
        martial_arts_quote_length: 2.0,
        martial_arts_students: vec![46, 47, 48],
        // The C# checks Students[slot], then resets Students[Club6Students[slot]].
        martial_arts_audible: vec![false, true, false],
        ..Default::default()
    };
    let opened = manager.update(&frame);
    assert_eq!(opened.activities_attended, 1);
    assert!(opened.end_final_events);
    assert!(!opened.play_martial_arts_quote);

    frame.window_scale = 0.9;
    let boundary = manager.update(&frame);
    assert!(!boundary.play_martial_arts_quote);
    assert_eq!(boundary.club_phase, 0);
    frame.window_scale = 1.0;
    let quote = manager.update(&frame);
    assert!(!quote.end_final_events);
    assert!(quote.play_martial_arts_quote);
    assert_eq!(quote.time_limit, 2.0);
    assert_eq!(manager.timer, 0.0);
    frame.delta_time = 2.0;
    let at_length = manager.update(&frame);
    assert!(!at_length.play_martial_arts_quote);
    assert!(at_length.martial_arts_volume_reset.is_empty());
    assert_eq!(at_length.club_phase, 1);
    frame.delta_time = 0.01;
    let after_length = manager.update(&frame);
    assert_eq!(after_length.martial_arts_volume_reset, vec![47]);
    assert_eq!(after_length.club_phase, 2);
    assert!(manager.update(&frame).martial_arts_volume_reset.is_empty());

    frame.xbox_a = true;
    let confirmed = manager.update(&frame);
    assert_eq!(confirmed.phase, 3);
    assert!(!confirmed.enable_police_darkness);
    frame.xbox_a = false;
    frame.window_scale = 0.1;
    assert!(!manager.update(&frame).enable_police_darkness);
    frame.window_scale = 0.09;
    let closed = manager.update(&frame);
    assert!(closed.enable_police_darkness);
    assert!(closed.update_reputation);
    assert!(closed.police_fade_out);
    assert_eq!(closed.activities_attended, 1);
}

#[test]
fn photography_and_cooking_apply_different_sitting_and_particle_effects() {
    let (mut cooking, cooking_input) = scene(ClubType::Cooking, &[21]);
    let effects = cooking.club_activity(&cooking_input);
    assert!(effects.contains(&SetAnimationLayer(21, SocialSit, 99)));
    assert!(effects.contains(&PlayAnimation(Student(21), SocialSit)));

    let (mut photography, photo_input) = scene(ClubType::Photography, &[56]);
    let effects = photography.club_activity(&photo_input);
    assert!(effects.contains(&SetAnimationWeight(56, SocialSit, 1.0)));
    assert!(effects.contains(&StopHearts(56)));
    assert!(effects.contains(&CrossFadeAnimation(Player, PlayerIdle)));
    assert!(!effects.contains(&PlayAnimation(Student(56), SocialSit)));
}

#[test]
fn sports_gardening_and_newspaper_preserve_their_distinct_outfit_and_audio_effects() {
    let cases = [
        (ClubType::Sports, 66, CurrentDestination, false, false),
        (ClubType::Gardening, 71, CurrentDestination, true, true),
        (ClubType::Newspaper, 36, StudentClubSpot(36), false, true),
    ];
    for (club, id, destination, quiet, clubwear) in cases {
        let (mut manager, input) = scene(club, &[id]);
        let effects = manager.club_activity(&input);
        assert!(effects.contains(&Place(Student(id), destination)));
        assert_eq!(effects.contains(&SetAudioVolume(id, 0.1)), quiet);
        assert_eq!(effects.contains(&ChangeClubwear(Player)), clubwear);
        assert_eq!(
            effects.contains(&ChangePlayerSchoolwear(2)),
            club == ClubType::Sports
        );
    }
}
