//! Port of `Globals.cs`: top-level save orchestration.

use crate::enums::{ClubType, EnumInt};
use crate::globals::*;
use crate::{game_globals, keys_helper, prefs};

pub fn key_exists(key: &str) -> bool {
    prefs::has_key(key)
}

pub fn delete(key: &str) {
    prefs::delete_key(key);
}

pub fn delete_collection_int(key: &str, used_keys: &[i32]) {
    for used in used_keys {
        prefs::delete_key(&format!("{key}{used}"));
    }
    keys_helper::delete(key);
}

pub fn delete_collection_string(key: &str, used_keys: &[String]) {
    for used in used_keys {
        prefs::delete_key(&format!("{key}{used}"));
    }
    keys_helper::delete(key);
}

pub fn save() {
    prefs::save();
}

/// Faithful port of `Globals.DeleteAll()`.
pub fn delete_all() {
    let profile = game_globals::profile();
    class_globals::delete_all();
    club_globals::delete_all();
    collectible_globals::delete_all();
    conversation_globals::delete_all();
    date_globals::delete_all();
    dating_globals::delete_all();
    event_globals::delete_all();
    game_globals::delete_all();
    home_globals::delete_all();
    mission_mode_globals::delete_all();
    player_globals::delete_all();
    pose_mode_globals::delete_all();
    scheme_globals::delete_all();
    school_globals::delete_all();
    senpai_globals::delete_all();
    student_globals::delete_all();
    task_globals::delete_all();
    yanvania_globals::delete_all();
    weapon_globals::delete_all();
    tutorial_globals::delete_all();
    counselor_globals::delete_all();
    yancord_globals::delete_all();
    corkboard_globals::delete_all();
    challenge_globals::delete_all();
    difficulty_globals::delete_all();
    audio_globals::delete_all();
    game_globals::set_profile(profile);
    date_globals::set_week(1);

    for i in 1..101 {
        student_globals::set_student_kidnapped(i, false);
        student_globals::set_student_arrested(i, false);
        student_globals::set_student_expelled(i, false);
        student_globals::set_student_dying(i, false);
        student_globals::set_student_dead(i, false);
    }
    for j in 1..20 {
        let club = ClubType::from_i32(j).unwrap_or(ClubType::None);
        club_globals::set_club_closed(club, false);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::globals::{date_globals, student_globals};
    use crate::prefs;

    #[test]
    fn delete_all_preserves_profile_and_resets_week() {
        prefs::reset();
        game_globals::set_profile(7);
        date_globals::set_week(4);
        student_globals::set_student_dead(42, true);
        delete_all();
        assert_eq!(game_globals::profile(), 7);
        assert_eq!(date_globals::week(), 1);
        assert!(!student_globals::get_student_dead(42));
    }

    #[test]
    fn delete_collection_removes_values_and_key_list() {
        prefs::reset();
        student_globals::set_student_dead(3, true);
        delete_collection_int(
            &format!("Profile_{}_StudentDead_", game_globals::profile()),
            &[3],
        );
        assert!(!prefs::has_key(&format!(
            "Profile_{}_StudentDead_3",
            game_globals::profile()
        )));
        assert!(!prefs::has_key(&format!(
            "Profile_{}_StudentDead_Keys",
            game_globals::profile()
        )));
    }
}
