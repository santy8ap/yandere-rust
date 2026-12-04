use yandere_core::counselor::{
    silence_clips, spawn_delinquents, update_highlight, CounselorState,
};
use yandere_core::globals::{counselor_globals, game_globals, student_globals};
use yandere_core::math::Vector3;
use yandere_core::prefs;

#[test]
fn highlight_wraps_selection_into_the_one_through_seven_range() {
    let mut selected = 0;
    update_highlight(&mut selected, Vector3::ZERO);
    assert_eq!(selected, 7);

    let mut selected = 8;
    update_highlight(&mut selected, Vector3::ZERO);
    assert_eq!(selected, 1);
}

#[test]
fn highlight_uses_selection_for_height_and_narcotics_visibility() {
    let mut selected = 6;
    let highlight = update_highlight(&mut selected, Vector3::new(10.0, 20.0, 30.0));
    assert!(highlight.narcotics_window_active);
    assert_eq!(highlight.local_position, Vector3::new(10.0, -100.0, 30.0));

    let mut selected = 5;
    let highlight = update_highlight(&mut selected, Vector3::new(10.0, 20.0, 30.0));
    assert!(!highlight.narcotics_window_active);
    assert_eq!(highlight.local_position, Vector3::new(10.0, -50.0, 30.0));
}

#[test]
fn silence_clips_replaces_only_the_first_eleven_entries() {
    let mut clips = vec![Some(1); 13];
    silence_clips(&mut clips, Some(99));

    assert!(clips[..11].iter().all(|clip| *clip == Some(99)));
    assert_eq!(clips[11], Some(1));
    assert_eq!(clips[12], Some(1));

    silence_clips(&mut [], Some(99));
}

#[test]
fn spawn_delinquents_selects_existing_students_76_through_80() {
    let mut students = vec![None; 80];
    students[75] = Some(100);
    students[77] = Some(200);
    students[79] = Some(300);

    assert_eq!(spawn_delinquents(&students), vec![76, 78, 80]);
    assert!(spawn_delinquents(&[]).is_empty());
}

#[test]
fn excuse_routes_load_and_save_all_six_globals() {
    prefs::reset();
    game_globals::set_profile(1);
    counselor_globals::set_blood_excuse_used(1);
    counselor_globals::set_insanity_excuse_used(2);
    counselor_globals::set_lewd_excuse_used(3);
    counselor_globals::set_theft_excuse_used(4);
    counselor_globals::set_trespass_excuse_used(5);
    counselor_globals::set_weapon_excuse_used(6);

    let mut state = CounselorState::new();
    state.load_excuses_used();
    assert_eq!(state.excuses_used, [1, 2, 3, 4, 5, 6]);

    state.excuses_used = [6, 5, 4, 3, 2, 1];
    state.save_excuses_used();
    assert_eq!(counselor_globals::blood_excuse_used(), 6);
    assert_eq!(counselor_globals::insanity_excuse_used(), 5);
    assert_eq!(counselor_globals::lewd_excuse_used(), 4);
    assert_eq!(counselor_globals::theft_excuse_used(), 3);
    assert_eq!(counselor_globals::trespass_excuse_used(), 2);
    assert_eq!(counselor_globals::weapon_excuse_used(), 1);
}

#[test]
fn save_counselor_data_persists_only_its_eighteen_counters() {
    prefs::reset();
    game_globals::set_profile(1);
    counselor_globals::set_blood_excuse_used(99);
    counselor_globals::set_reported_alcohol(true);
    student_globals::set_expel_progress(4);

    let state = CounselorState {
        counselor_punishments: 7,
        counselor_visits: 8,
        counselor_tape: 1,
        visits: [1, 2, 3, 4, 5, 6],
        blames_used: [6, 5, 4, 3, 2, 1],
        apologies_used: 9,
        weapons_banned: 2,
        delinquent_punishments: 3,
        ..Default::default()
    };
    state.save_counselor_data();

    assert_eq!(counselor_globals::counselor_punishments(), 7);
    assert_eq!(counselor_globals::counselor_visits(), 8);
    assert_eq!(counselor_globals::counselor_tape(), 1);
    assert_eq!(counselor_globals::blood_visits(), 1);
    assert_eq!(counselor_globals::insanity_visits(), 2);
    assert_eq!(counselor_globals::lewd_visits(), 3);
    assert_eq!(counselor_globals::theft_visits(), 4);
    assert_eq!(counselor_globals::trespass_visits(), 5);
    assert_eq!(counselor_globals::weapon_visits(), 6);
    assert_eq!(counselor_globals::blood_blame_used(), 6);
    assert_eq!(counselor_globals::insanity_blame_used(), 5);
    assert_eq!(counselor_globals::lewd_blame_used(), 4);
    assert_eq!(counselor_globals::theft_blame_used(), 3);
    assert_eq!(counselor_globals::trespass_blame_used(), 2);
    assert_eq!(counselor_globals::weapon_blame_used(), 1);
    assert_eq!(counselor_globals::apologies_used(), 9);
    assert_eq!(counselor_globals::weapons_banned(), 2);
    assert_eq!(counselor_globals::delinquent_punishments(), 3);

    assert_eq!(counselor_globals::blood_excuse_used(), 99);
    assert!(counselor_globals::reported_alcohol());
    assert_eq!(student_globals::expel_progress(), 4);
}
