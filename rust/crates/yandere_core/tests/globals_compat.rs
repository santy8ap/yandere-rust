//! Key-compatibility tests for the generated globals.
//!
//! These assert the exact `PlayerPrefs` key strings used by the decompiled C#.
//! Several original keys are intentionally odd (trailing underscores, missing
//! separators); those are asserted here so a future cleanup cannot silently
//! break save compatibility.

use yandere_core::date_and_time::DayOfWeek;
use yandere_core::enums::ClubType;
use yandere_core::math::{Color, Vector2, Vector3};
use yandere_core::prefs::{self, PrefValue};
use yandere_core::{
    club_globals, conversation_globals, date_globals, game_globals, option_globals,
    player_globals, pose_mode_globals, student_globals,
};

fn int(key: &str) -> i32 {
    prefs::get_int(key)
}

fn string(key: &str) -> String {
    prefs::get_string(key)
}

fn has(key: &str) -> bool {
    prefs::has_key(key)
}

#[test]
fn profile_and_simple_properties() {
    prefs::reset();
    game_globals::set_profile(3);
    assert_eq!(int("Profile"), 3);

    club_globals::set_club(ClubType::Cooking);
    assert_eq!(int("Profile_3_Club"), ClubType::Cooking as i32);
    assert_eq!(club_globals::club(), ClubType::Cooking);

    // The C# property really is named with a trailing underscore.
    club_globals::set_activities_attended(5);
    assert_eq!(int("Profile_3_ActivitiesAttended_"), 5);

    date_globals::set_weekday(DayOfWeek::Friday);
    assert_eq!(int("Profile_3_Weekday"), 5);
    assert_eq!(date_globals::weekday(), DayOfWeek::Friday);
}

#[test]
fn indexed_keys_and_key_lists() {
    prefs::reset();
    game_globals::set_profile(3);

    club_globals::set_club_closed(ClubType::Cooking, true);
    assert_eq!(int("Profile_3_ClubClosed_1"), 1);
    assert_eq!(string("Profile_3_ClubClosed_Keys"), "1");
    assert_eq!(
        club_globals::keys_of_club_closed(),
        vec![ClubType::Cooking]
    );

    student_globals::set_student_dead(5, true);
    assert_eq!(int("Profile_3_StudentDead_5"), 1);
    assert_eq!(string("Profile_3_StudentDead_Keys"), "5");
    assert!(student_globals::get_student_dead(5));
}

#[test]
fn vector_color_and_pair_collections() {
    prefs::reset();
    game_globals::set_profile(3);

    player_globals::set_photo_position(2, Vector2::new(1.5, -2.0));
    assert_eq!(prefs::get_float("Profile_3_PhotoPosition_2_X"), 1.5);
    assert_eq!(prefs::get_float("Profile_3_PhotoPosition_2_Y"), -2.0);
    assert_eq!(player_globals::get_photo_position(2), Vector2::new(1.5, -2.0));
    assert_eq!(string("Profile_3_PhotoPosition_Keys"), "2");

    student_globals::set_student_color(4, Color::new(0.1, 0.2, 0.3, 1.0));
    assert_eq!(prefs::get_float("Profile_3_StudentColor_4_R"), 0.1);
    assert_eq!(prefs::get_float("Profile_3_StudentColor_4_A"), 1.0);
    assert_eq!(
        student_globals::get_student_color(4),
        Color::new(0.1, 0.2, 0.3, 1.0)
    );
    assert_eq!(string("Profile_3_StudentColor_Keys"), "4");

    pose_mode_globals::set_pose_position(Vector3::new(1.0, 2.0, 3.0));
    assert_eq!(prefs::get_float("Profile_3_PosePosition_X"), 1.0);
    assert_eq!(prefs::get_float("Profile_3_PosePosition_Z"), 3.0);

    conversation_globals::set_topic_learned_by_student(2, 9, true);
    assert_eq!(int("Profile_3_TopicLearnedByStudent_2_9"), 1);
    assert_eq!(string("Profile_3_TopicLearnedByStudent_Keys"), "2^9");
    assert_eq!(
        conversation_globals::keys_of_topic_learned_by_student(),
        vec![(2, 9)]
    );
}

#[test]
fn original_key_quirks_are_preserved() {
    prefs::reset();
    game_globals::set_profile(3);

    // CannotBringItem has no underscore before the id.
    player_globals::set_cannot_bring_item(7, true);
    assert_eq!(int("Profile_3_CannotBringItem7"), 1);
    assert_eq!(string("Profile_3_CannotBringItemKeys"), "7");
    assert_eq!(
        player_globals::keys_of_cannot_bring_item(),
        vec!["7".to_owned()]
    );

    // Options are global (profile 0), not per-profile.
    option_globals::set_disable_bloom(true);
    assert_eq!(int("Profile_0_DisableBloom"), 1);
    assert_eq!(int("Profile"), 3);

    // GameGlobals.MostRecentSlot uses the unprofiled key.
    game_globals::set_most_recent_slot(4);
    assert_eq!(int("MostRecentSlot"), 4);
}

#[test]
fn game_globals_delete_all_preserves_profile_and_most_recent_slot() {
    prefs::reset();
    game_globals::set_profile(3);
    game_globals::set_censor_blood(true);
    game_globals::set_most_recent_slot(4);

    game_globals::delete_all();

    assert_eq!(game_globals::profile(), 3);
    assert!(!has("Profile_3_CensorBlood"));
    // The original DeleteAll deletes the *profiled* MostRecentSlot key, which
    // is not the key used by the property; the property value survives.
    assert_eq!(int("MostRecentSlot"), 4);
}

#[test]
fn delete_all_removes_indexed_collections() {
    prefs::reset();
    game_globals::set_profile(3);
    student_globals::set_student_dead(5, true);
    conversation_globals::set_topic_learned_by_student(2, 9, true);

    student_globals::delete_all();
    assert!(!has("Profile_3_StudentDead_5"));
    assert!(!has("Profile_3_StudentDead_Keys"));

    conversation_globals::delete_all();
    assert!(!has("Profile_3_TopicLearnedByStudent_2_9"));
    assert!(!has("Profile_3_TopicLearnedByStudent_Keys"));
}

#[test]
fn pref_values_are_stored_with_the_right_type() {
    prefs::reset();
    game_globals::set_profile(3);
    // The original hardcodes "Profile__CensorBlood"; the Rust port fixes the
    // missing profile id, so this is now a normal per-profile key.
    game_globals::set_censor_blood(true);
    player_globals::set_money(12.5);

    let snapshot = prefs::snapshot();
    assert_eq!(snapshot.get("Profile_3_CensorBlood"), Some(&PrefValue::Int(1)));
    assert_eq!(
        snapshot.get("Profile_3_Money"),
        Some(&PrefValue::Float(12.5))
    );
}
