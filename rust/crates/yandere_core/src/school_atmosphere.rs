//! Classification, visual/audio scaling, and daily updates of the school's
//! atmosphere for the active save profile.

use serde::{Deserialize, Serialize};

use crate::enums::SchoolAtmosphereType;
use crate::globals::school_globals;
use crate::math::clamp01;

/// Classify an atmosphere value. Each threshold belongs to the lower band.
pub fn classify(value: f32) -> SchoolAtmosphereType {
    if value > 2.0 / 3.0 {
        SchoolAtmosphereType::High
    } else if value > 1.0 / 3.0 {
        SchoolAtmosphereType::Medium
    } else {
        SchoolAtmosphereType::Low
    }
}

/// Classify the school atmosphere saved for the active profile.
pub fn current() -> SchoolAtmosphereType {
    classify(school_globals::school_atmosphere())
}

/// Clamps atmosphere into `[0.0, 1.0]` (`CalendarScript.Start` / `ImproveSchoolAtmosphere`).
pub fn clamp_atmosphere(value: f32) -> f32 {
    clamp01(value)
}

/// Daily `+0.05` recovery (`CalendarScript.Start` / `Skip`) when security is normal
/// and atmosphere has not dropped since the previous check.
pub fn recover_overnight(atmosphere: f32, previous_atmosphere: f32, high_security: bool) -> f32 {
    let next = if !high_security && atmosphere >= previous_atmosphere {
        atmosphere + 0.05
    } else {
        atmosphere
    };
    clamp_atmosphere(next)
}

/// Visual and audio scaling driven by `SchoolAtmosphere` in `CalendarScript.ImproveSchoolAtmosphere`
/// and `CalendarScript.Update`.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct AtmosphereVisuals {
    pub sun_alpha: f32,
    pub cloud_alpha: f32,
    pub desaturation: f32,
    pub vignette_intensity: f32,
    pub vignette_blur: f32,
    pub vignette_chromatic_aberration: f32,
    pub calendar_jingle_pitch: f32,
}

impl AtmosphereVisuals {
    pub fn from_atmosphere(atmosphere: f32) -> Self {
        let darkness = 1.0 - atmosphere;
        Self {
            sun_alpha: atmosphere,
            cloud_alpha: darkness,
            desaturation: darkness,
            vignette_intensity: darkness * 5.0,
            vignette_blur: darkness,
            vignette_chromatic_aberration: darkness,
            calendar_jingle_pitch: 1.0 - (0.8 - atmosphere * 0.8),
        }
    }

    pub fn percent_label(atmosphere: f32) -> String {
        format!("{:.0}%", atmosphere * 100.0)
    }
}

/// End-of-day atmosphere adjustments (`EndOfDayScript.cs` and `PoliceScript.KillStudents`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct EndOfDayAtmosphereInput {
    pub kidnapped_today: bool,
    pub arrests: i32,
    pub expelled_delinquents: bool,
    pub newspaper_atmosphere_article: bool,
    pub language_grade: i32,
    pub non_council_deaths: i32,
    pub council_deaths: i32,
    pub corpses: i32,
    pub drown_victims: i32,
    pub uncounted_limbs: i32,
}

/// Computes `(new_atmosphere, high_security_triggered)` for end-of-day events.
pub fn apply_end_of_day_deltas(
    mut atmosphere: f32,
    input: &EndOfDayAtmosphereInput,
) -> (f32, bool) {
    if input.kidnapped_today {
        atmosphere -= 0.1;
    }
    atmosphere -= (input.non_council_deaths + input.council_deaths) as f32 * 0.1;
    if input.council_deaths > 0 {
        atmosphere -= input.council_deaths as f32;
    }
    if input.corpses > 0 {
        atmosphere -= input.corpses as f32 * 0.1;
    }
    if input.drown_victims > 0 {
        atmosphere -= input.drown_victims as f32 * 0.1;
    }
    if input.uncounted_limbs > 0 {
        atmosphere -= input.uncounted_limbs as f32 * 0.1;
    }
    if input.arrests > 0 {
        atmosphere += 0.5;
    }
    if input.expelled_delinquents {
        atmosphere += 0.25;
    }
    if input.newspaper_atmosphere_article {
        atmosphere += 0.2 * (1.0 + input.language_grade as f32 * 0.2);
    }
    (atmosphere, input.council_deaths > 0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::enums::SchoolAtmosphereType::{High, Low, Medium};
    use crate::{game_globals, prefs};

    #[test]
    fn classification_changes_just_above_each_threshold() {
        // IEEE 754 binary32 encodings of one and two thirds, rounded to nearest.
        let one_third = 0x3eaa_aaab;
        let two_thirds = 0x3f2a_aaab;
        assert_eq!(classify(f32::from_bits(one_third)), Low);
        assert_eq!(classify(f32::from_bits(one_third + 1)), Medium);
        assert_eq!(classify(f32::from_bits(two_thirds)), Medium);
        assert_eq!(classify(f32::from_bits(two_thirds + 1)), High);
    }

    #[test]
    fn classifies_non_finite_values() {
        assert_eq!(classify(f32::NEG_INFINITY), Low);
        assert_eq!(classify(f32::INFINITY), High);
        assert_eq!(classify(f32::NAN), Low);
    }

    #[test]
    fn current_reads_the_active_profile() {
        prefs::reset();
        game_globals::set_profile(1);
        school_globals::set_school_atmosphere(1.0);
        assert_eq!(current(), High);

        game_globals::set_profile(2);
        assert_eq!(current(), Low);
        school_globals::set_school_atmosphere(0.5);
        assert_eq!(current(), Medium);

        game_globals::set_profile(1);
        assert_eq!(current(), High);
    }

    #[test]
    fn recovery_and_end_of_day_deltas() {
        assert!((recover_overnight(0.7, 0.7, false) - 0.75).abs() < 1e-6);
        assert_eq!(recover_overnight(0.98, 0.98, false), 1.0);
        assert_eq!(recover_overnight(0.7, 0.8, false), 0.7);
        assert_eq!(recover_overnight(0.7, 0.7, true), 0.7);

        let (next, high_sec) = apply_end_of_day_deltas(
            1.0,
            &EndOfDayAtmosphereInput {
                kidnapped_today: true,
                non_council_deaths: 1,
                corpses: 1,
                newspaper_atmosphere_article: true,
                language_grade: 5,
                ..Default::default()
            },
        );
        assert!(!high_sec);
        // 1.0 - 0.1 - 0.1 - 0.1 + 0.2 * 2.0 = 1.1 (not clamped until CalendarScript)
        assert!((next - 1.1).abs() < 1e-6);

        let (council_drop, triggered) = apply_end_of_day_deltas(
            0.9,
            &EndOfDayAtmosphereInput {
                council_deaths: 1,
                ..Default::default()
            },
        );
        assert!(triggered);
        assert!((council_drop - (-0.2)).abs() < 1e-6);
        assert_eq!(AtmosphereVisuals::percent_label(0.75), "75%");
    }
}
