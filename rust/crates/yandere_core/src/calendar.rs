//! Engine-independent port of `CalendarScript.cs`: day/week progression,
//! day skipping, prisoner health decay, seed growth, and rival-status reset.

use serde::{Deserialize, Serialize};

use crate::date_and_time::DayOfWeek;
use crate::enums::ClubType;
use crate::globals::{
    class_globals, club_globals, collectible_globals, counselor_globals, date_globals,
    dating_globals, event_globals, game_globals, home_globals, scheme_globals, school_globals,
    student_globals,
};
use crate::school_atmosphere::{clamp_atmosphere, recover_overnight};

const MEMORIAL_SETTERS: [fn(i32); 9] = [
    student_globals::set_memorial_student1,
    student_globals::set_memorial_student2,
    student_globals::set_memorial_student3,
    student_globals::set_memorial_student4,
    student_globals::set_memorial_student5,
    student_globals::set_memorial_student6,
    student_globals::set_memorial_student7,
    student_globals::set_memorial_student8,
    student_globals::set_memorial_student9,
];

const PRISONER_GETTERS: [fn() -> i32; 10] = [
    student_globals::prisoner1,
    student_globals::prisoner2,
    student_globals::prisoner3,
    student_globals::prisoner4,
    student_globals::prisoner5,
    student_globals::prisoner6,
    student_globals::prisoner7,
    student_globals::prisoner8,
    student_globals::prisoner9,
    student_globals::prisoner10,
];

/// Months displayed on the 1989 calendar (`CalendarScript.UpdateMonthLabel`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum EightiesMonth {
    April,
    May,
    June,
}

impl EightiesMonth {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::April => "APRIL",
            Self::May => "MAY",
            Self::June => "JUNE",
        }
    }
}

/// Destination scene after confirming `Continue` on the calendar screen.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ContinueDestination {
    Home,
    PostAmai,
    BusStop,
    EightiesCutscene { cutscene_id: i32 },
}

/// Result of [`begin_calendar_screen`] (`CalendarScript.Start` globals setup).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CalendarInitResult {
    pub invalid_save_week: bool,
    pub atmosphere: f32,
    pub corpses: i32,
}

/// Result of [`skip_day`] (`CalendarScript` skip confirmation).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SkipDayResult {
    pub awarded_study_points: i32,
    pub new_weekday: DayOfWeek,
    pub atmosphere: f32,
    pub can_continue_skipping: bool,
}

/// Month name for 1989 mode (`CalendarScript.UpdateMonthLabel`).
pub fn eighties_month(week: i32, weekday: DayOfWeek) -> EightiesMonth {
    if (week == 9 && (weekday as i32) > (DayOfWeek::Wednesday as i32)) || week > 9 {
        EightiesMonth::June
    } else if (week == 5 && (weekday as i32) > (DayOfWeek::Sunday as i32)) || week > 5 {
        EightiesMonth::May
    } else {
        EightiesMonth::April
    }
}

/// Day-of-month numbers (`DayNumber[1..=7]`) for 1989 weeks `1..=11`.
pub const fn eighties_week_dates(week: i32) -> Option<[u8; 7]> {
    Some(match week {
        1 => [2, 3, 4, 5, 6, 7, 8],
        2 => [9, 10, 11, 12, 13, 14, 15],
        3 => [16, 17, 18, 19, 20, 21, 22],
        4 => [23, 24, 25, 26, 27, 28, 29],
        5 => [30, 1, 2, 3, 4, 5, 6],
        6 => [7, 8, 9, 10, 11, 12, 13],
        7 => [14, 15, 16, 17, 18, 19, 20],
        8 => [21, 22, 23, 24, 25, 26, 27],
        9 => [28, 29, 30, 31, 1, 2, 3],
        10 => [4, 5, 6, 7, 8, 9, 10],
        11 => [11, 12, 13, 14, 15, 16, 17],
        _ => return None,
    })
}

/// Clears `MemorialStudents` and `MemorialStudent1..9`.
pub fn clear_memorial_students() {
    student_globals::set_memorial_students(0);
    for set_slot in MEMORIAL_SETTERS {
        set_slot(0);
    }
}

/// Counts occupied basement prisoner slots whose `StudentHealth == 0`
/// (`CalendarScript.GetNumberOfCorpses`).
pub fn count_prisoner_corpses() -> i32 {
    PRISONER_GETTERS
        .iter()
        .filter(|get_id| {
            let id = get_id();
            id != 0 && student_globals::get_student_health(id) == 0
        })
        .count() as i32
}

/// Applies daily health decay (`10 + corpses * 5`) to all occupied prisoner
/// slots (`CalendarScript.ReducePrisonerHealth`).
pub fn reduce_prisoner_health(corpses: i32) {
    let damage = 10 + corpses * 5;
    for get_id in PRISONER_GETTERS {
        let id = get_id();
        if id != 0 {
            let health = student_globals::get_student_health(id);
            student_globals::set_student_health(id, health - damage);
        }
    }
}

/// Advances planted seed growth timers (`CalendarScript.UpdateSeeds`).
pub fn update_seeds() {
    if school_globals::seeds() > 0 {
        school_globals::set_seed_progress(school_globals::seed_progress() + 1);
    }
    if school_globals::biology_seeds() > 0 {
        school_globals::set_biology_seed_progress(school_globals::biology_seed_progress() + 1);
    }
}

/// Applies `CalendarScript.Start` globals initialization and overnight updates.
/// Does not delete the save file on invalid week; reports `invalid_save_week`.
pub fn begin_calendar_screen() -> CalendarInitResult {
    if school_globals::school_atmosphere() < 0.0 {
        school_globals::set_school_atmosphere(0.0);
    }
    let week = date_globals::week();
    let eighties = game_globals::eighties();
    let invalid_save_week = week == 0 || (!eighties && week > 3);

    if game_globals::rival_elimination_id() == 0 && student_globals::get_student_dead(10 + week) {
        game_globals::set_rival_elimination_id(1);
    }

    if !school_globals::school_atmosphere_set() {
        school_globals::set_school_atmosphere_set(true);
        school_globals::set_school_atmosphere(1.0);
    }

    let mut corpses = 0;
    if date_globals::pass_days() > 0 {
        let current = school_globals::school_atmosphere();
        let previous = school_globals::previous_school_atmosphere();
        let recovered = recover_overnight(current, previous, school_globals::high_security());
        if !school_globals::high_security() && current >= previous {
            corpses = count_prisoner_corpses();
            reduce_prisoner_health(corpses);
        }
        school_globals::set_school_atmosphere(recovered);
    }

    let clamped = clamp_atmosphere(school_globals::school_atmosphere());
    school_globals::set_school_atmosphere(clamped);
    school_globals::set_previous_school_atmosphere(clamped);
    date_globals::set_day_passed(true);

    CalendarInitResult {
        invalid_save_week,
        atmosphere: clamped,
        corpses,
    }
}

/// Consumes `DateGlobals.PassDays` / `ForceSkip` (`CalendarScript.Update` lines 457-494).
/// Returns the number of days advanced.
pub fn advance_pass_days(skipping: bool) -> i32 {
    let mut advanced = 0;
    if date_globals::weekday() == DayOfWeek::Friday && !skipping {
        return 0;
    }
    let mut force_once = (date_globals::week() == 1
        && date_globals::weekday() == DayOfWeek::Sunday)
        || date_globals::force_skip();
    if date_globals::force_skip() {
        date_globals::set_force_skip(false);
    }

    while force_once
        || (date_globals::pass_days() > 0
            && date_globals::weekday() != DayOfWeek::Saturday
            && date_globals::weekday() != DayOfWeek::Sunday)
    {
        update_seeds();
        date_globals::set_gameplay_day(date_globals::gameplay_day() + 1);
        date_globals::set_pass_days(date_globals::pass_days() - 1);
        date_globals::set_weekday(date_globals::weekday().next());
        force_once = false;
        advanced += 1;
    }
    advanced
}

/// Whether the Skip button remains enabled after skipping (`CalendarScript.cs` lines 603-613).
pub fn can_skip_after(
    weekday: DayOfWeek,
    week: i32,
    eighties: bool,
    rival_elimination_id: i32,
    alternate_timeline: bool,
) -> bool {
    let blocked = (rival_elimination_id == 0 && weekday == DayOfWeek::Friday)
        || (alternate_timeline && weekday == DayOfWeek::Friday && week == 9)
        || (weekday as i32) > (DayOfWeek::Friday as i32);
    if blocked {
        eighties && weekday == DayOfWeek::Sunday
    } else {
        true
    }
}

/// Skips one day from the Calendar screen (`CalendarScript.cs` lines 570-616).
pub fn skip_day(corpses: i32) -> SkipDayResult {
    if student_globals::memorial_students() > 0 {
        clear_memorial_students();
    }
    let weekday = date_globals::weekday();
    let awarded_study_points = if weekday != DayOfWeek::Sunday && weekday != DayOfWeek::Saturday {
        class_globals::set_bonus_study_points(class_globals::bonus_study_points() + 10);
        10
    } else {
        0
    };
    update_seeds();
    game_globals::set_senpai_mourning(false);
    game_globals::set_show_abduction(false);

    let new_weekday = weekday.next();
    date_globals::set_weekday(new_weekday);

    let atmosphere = recover_overnight(
        school_globals::school_atmosphere(),
        school_globals::previous_school_atmosphere(),
        school_globals::high_security(),
    );
    school_globals::set_school_atmosphere(atmosphere);
    school_globals::set_previous_school_atmosphere(atmosphere);
    reduce_prisoner_health(corpses);

    let can_continue_skipping = can_skip_after(
        new_weekday,
        date_globals::week(),
        game_globals::eighties(),
        game_globals::rival_elimination_id(),
        game_globals::alternate_timeline(),
    );

    SkipDayResult {
        awarded_study_points,
        new_weekday,
        atmosphere,
        can_continue_skipping,
    }
}

/// Resets rival-scoped progress before a new week (`CalendarScript.ResetRivalStatus`).
pub fn reset_rival_status() {
    game_globals::set_rival_elimination_id(0);
    game_globals::set_specific_elimination_id(0);
    event_globals::set_learned_about_photographer(false);
    if date_globals::week() == 2 {
        event_globals::set_learned_amai_secret1(false);
        event_globals::set_learned_amai_secret2(false);
    }
    game_globals::set_stealth_mission_unlocked(false);
    scheme_globals::set_embarassing_secret(false);

    counselor_globals::set_reported_alcohol(false);
    counselor_globals::set_reported_cheating(false);
    counselor_globals::set_reported_cigarettes(false);
    counselor_globals::set_reported_condoms(false);
    counselor_globals::set_reported_theft(false);

    student_globals::set_expel_progress(0);
    dating_globals::set_rival_sabotaged(0);
    dating_globals::set_suitor_progress(0);
    dating_globals::set_affection(0.0);

    student_globals::set_custom_suitor(false);
    student_globals::set_custom_suitor_hair(0);
    student_globals::set_custom_suitor_accessory(0);
    student_globals::set_custom_suitor_black(false);
    student_globals::set_custom_suitor_jewelry(0);
    student_globals::set_custom_suitor_eyewear(0);
    student_globals::set_custom_suitor_tan(false);

    for topic in 1..26 {
        dating_globals::set_topic_discussed(topic, false);
    }
    for id in 1..11 {
        dating_globals::set_compliment_given(id, false);
        dating_globals::set_suitor_check(id, false);
    }
    for id in 1..4 {
        dating_globals::set_trait_demonstrated(id, 0);
        dating_globals::set_suitor_trait(id, 0);
    }

    collectible_globals::set_matchmaking_gifts(0);
    for id in 6..10 {
        collectible_globals::set_gift_purchased(id, false);
    }
    for id in 1..5 {
        collectible_globals::set_gift_given(id, false);
    }
    club_globals::set_activities_attended(0);
    game_globals::set_corkboard_scene(true);
    for bug in 1..10 {
        collectible_globals::set_bug_placed(bug, false);
    }
}

/// Applies `Continue` transitions on the calendar (`CalendarScript.cs` lines 737-793).
pub fn finish_calendar_day() -> ContinueDestination {
    let weekday = date_globals::weekday();
    if weekday == DayOfWeek::Saturday
        && club_globals::club() != ClubType::None
        && club_globals::activities_attended() == 0
    {
        club_globals::set_club_kicked(club_globals::club(), true);
        club_globals::set_club(ClubType::None);
    }
    if home_globals::night() {
        home_globals::set_night(false);
    }

    let eighties = game_globals::eighties();
    let week = date_globals::week();
    if weekday == DayOfWeek::Saturday {
        if !eighties {
            if game_globals::rival_elimination_id() == 0 {
                game_globals::set_rival_elimination_id(1);
            }
            game_globals::set_rival_eliminations(week, game_globals::rival_elimination_id());
            game_globals::set_specific_eliminations(week, game_globals::specific_elimination_id());
            if student_globals::memorial_students() > 0 {
                clear_memorial_students();
            }
            ContinueDestination::BusStop
        } else {
            let cutscene_id = week + 1;
            game_globals::set_eighties_cutscene_id(cutscene_id);
            ContinueDestination::EightiesCutscene { cutscene_id }
        }
    } else {
        if weekday == DayOfWeek::Sunday && !eighties {
            home_globals::set_night(true);
        }
        if !eighties && week == 3 {
            ContinueDestination::PostAmai
        } else {
            ContinueDestination::Home
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::prefs;

    #[test]
    fn eighties_months_and_week_dates_match_calendar_table() {
        assert_eq!(eighties_month(5, DayOfWeek::Sunday), EightiesMonth::April);
        assert_eq!(eighties_month(5, DayOfWeek::Monday), EightiesMonth::May);
        assert_eq!(eighties_month(9, DayOfWeek::Wednesday), EightiesMonth::May);
        assert_eq!(eighties_month(9, DayOfWeek::Thursday), EightiesMonth::June);
        assert_eq!(eighties_week_dates(1), Some([2, 3, 4, 5, 6, 7, 8]));
        assert_eq!(eighties_week_dates(9), Some([28, 29, 30, 31, 1, 2, 3]));
        assert_eq!(eighties_week_dates(12), None);
    }

    #[test]
    fn prisoner_corpses_and_health_decay() {
        prefs::reset();
        game_globals::set_profile(1);
        student_globals::set_prisoner1(20);
        student_globals::set_student_health(20, 0);
        student_globals::set_prisoner2(21);
        student_globals::set_student_health(21, 80);

        let corpses = count_prisoner_corpses();
        assert_eq!(corpses, 1);
        reduce_prisoner_health(corpses); // 10 + 1 * 5 = 15
        assert_eq!(student_globals::get_student_health(20), -15);
        assert_eq!(student_globals::get_student_health(21), 65);
    }

    #[test]
    fn begin_calendar_and_pass_days_advance_weekdays_and_recover_atmosphere() {
        prefs::reset();
        game_globals::set_profile(1);
        date_globals::set_week(1);
        date_globals::set_weekday(DayOfWeek::Sunday);
        date_globals::set_pass_days(1);
        school_globals::set_school_atmosphere_set(true);
        school_globals::set_school_atmosphere(0.8);
        school_globals::set_previous_school_atmosphere(0.8);
        school_globals::set_seeds(1);

        let init = begin_calendar_screen();
        assert!(!init.invalid_save_week);
        assert!((init.atmosphere - 0.85).abs() < 1e-6);
        assert!(date_globals::day_passed());

        let days = advance_pass_days(false);
        assert_eq!(days, 1);
        assert_eq!(date_globals::weekday(), DayOfWeek::Monday);
        assert_eq!(date_globals::gameplay_day(), 1);
        assert_eq!(school_globals::seed_progress(), 1);
    }

    #[test]
    fn skip_day_awards_study_points_clears_memorials_and_checks_friday_block() {
        prefs::reset();
        game_globals::set_profile(1);
        date_globals::set_week(1);
        date_globals::set_weekday(DayOfWeek::Thursday);
        student_globals::set_memorial_students(2);
        student_globals::set_memorial_student1(11);
        student_globals::set_memorial_student2(12);
        school_globals::set_school_atmosphere(0.98);
        school_globals::set_previous_school_atmosphere(0.98);

        let result = skip_day(0);
        assert_eq!(result.awarded_study_points, 10);
        assert_eq!(result.new_weekday, DayOfWeek::Friday);
        assert_eq!(result.atmosphere, 1.0);
        assert!(!result.can_continue_skipping);
        assert_eq!(student_globals::memorial_students(), 0);
        assert_eq!(student_globals::memorial_student1(), 0);
        assert_eq!(class_globals::bonus_study_points(), 10);
    }

    #[test]
    fn reset_rival_status_and_saturday_finish() {
        prefs::reset();
        game_globals::set_profile(1);
        date_globals::set_week(2);
        date_globals::set_weekday(DayOfWeek::Saturday);
        club_globals::set_club(ClubType::Drama);
        club_globals::set_activities_attended(0);
        dating_globals::set_affection(55.0);
        dating_globals::set_topic_discussed(3, true);
        collectible_globals::set_bug_placed(4, true);

        let dest = finish_calendar_day();
        assert_eq!(dest, ContinueDestination::BusStop);
        assert_eq!(club_globals::club(), ClubType::None);
        assert!(club_globals::get_club_kicked(ClubType::Drama));
        assert_eq!(game_globals::get_rival_eliminations(2), 1);

        reset_rival_status();
        assert_eq!(dating_globals::affection(), 0.0);
        assert!(!dating_globals::get_topic_discussed(3));
        assert!(!collectible_globals::get_bug_placed(4));
        assert!(game_globals::corkboard_scene());
    }
}
