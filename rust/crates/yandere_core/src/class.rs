//! Engine-independent port of `ClassScript.cs`, `PortalScript.CheckForLateness`,
//! class attendance study points, `YandereScript.UpdateNumbness`, and
//! `ComputerGamesScript` stat bonuses.

use serde::{Deserialize, Serialize};

use crate::enums::ClubType;
use crate::globals::{class_globals, player_globals};
use crate::math::clamp01;

/// The five school subjects in `ClassScript`.
#[repr(i32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Subject {
    Biology = 1,
    Chemistry = 2,
    Language = 3,
    Physical = 4,
    Psychology = 5,
}

impl Subject {
    pub const ALL: [Self; 5] = [
        Self::Biology,
        Self::Chemistry,
        Self::Language,
        Self::Physical,
        Self::Psychology,
    ];

    pub const fn from_index(index: i32) -> Option<Self> {
        match index {
            1 => Some(Self::Biology),
            2 => Some(Self::Chemistry),
            3 => Some(Self::Language),
            4 => Some(Self::Physical),
            5 => Some(Self::Psychology),
            _ => None,
        }
    }

    pub const fn array_index(self) -> usize {
        (self as i32 - 1) as usize
    }

    pub const fn name(self) -> &'static str {
        match self {
            Self::Biology => "Biology",
            Self::Chemistry => "Chemistry",
            Self::Language => "Language",
            Self::Physical => "Physical",
            Self::Psychology => "Psychology",
        }
    }

    pub const fn rank_up_title(self) -> &'static str {
        match self {
            Self::Biology => "BIOLOGY RANK UP",
            Self::Chemistry => "CHEMISTRY RANK UP",
            Self::Language => "LANGUAGE RANK UP",
            Self::Physical => "PHYSICAL RANK UP",
            Self::Psychology => "PSYCHOLOGY RANK UP",
        }
    }
}

/// One rank advancement produced by `ClassScript.CheckForGradeUp`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct GradeUp {
    pub subject: Subject,
    pub grade: i32,
}

/// Study points, subject ranks, and temporary stat bonuses for the player.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ClassState {
    pub subjects: [i32; 5],
    pub grades: [i32; 5],
    pub bonuses: [i32; 5],
    pub temp: [i32; 5],
    pub starting_points: i32,
    pub bonus_points: i32,
    pub study_points: i32,
    pub seduction: i32,
    pub numbness: i32,
    pub enlightenment: i32,
    pub seduction_bonus: i32,
    pub numbness_bonus: i32,
    pub social_bonus: i32,
    pub stealth_bonus: i32,
    pub speed_bonus: i32,
    pub enlightenment_bonus: i32,
}

impl ClassState {
    pub fn new() -> Self {
        Self::default()
    }

    /// Loads persisted class and player stats (`ClassScript.GetStats`).
    pub fn load_from_globals() -> Self {
        Self {
            subjects: [
                class_globals::biology(),
                class_globals::chemistry(),
                class_globals::language(),
                class_globals::physical(),
                class_globals::psychology(),
            ],
            grades: [
                class_globals::biology_grade(),
                class_globals::chemistry_grade(),
                class_globals::language_grade(),
                class_globals::physical_grade(),
                class_globals::psychology_grade(),
            ],
            bonuses: [
                class_globals::biology_bonus(),
                class_globals::chemistry_bonus(),
                class_globals::language_bonus(),
                class_globals::physical_bonus(),
                class_globals::psychology_bonus(),
            ],
            temp: [0; 5],
            starting_points: 0,
            bonus_points: class_globals::bonus_study_points(),
            study_points: 0,
            seduction: player_globals::seduction(),
            numbness: player_globals::numbness(),
            enlightenment: player_globals::enlightenment(),
            seduction_bonus: player_globals::seduction_bonus(),
            numbness_bonus: player_globals::numbness_bonus(),
            social_bonus: player_globals::social_bonus(),
            stealth_bonus: player_globals::stealth_bonus(),
            speed_bonus: 0,
            enlightenment_bonus: player_globals::enlightenment_bonus(),
        }
    }

    /// Persists end-of-day study progress (`EndOfDayScript` lines 2882-2894, 2933).
    pub fn save_end_of_day_to_globals(&self) {
        class_globals::set_biology(self.points(Subject::Biology));
        class_globals::set_chemistry(self.points(Subject::Chemistry));
        class_globals::set_language(self.points(Subject::Language));
        class_globals::set_physical(self.points(Subject::Physical));
        class_globals::set_psychology(self.points(Subject::Psychology));

        class_globals::set_biology_grade(self.grade(Subject::Biology));
        class_globals::set_chemistry_grade(self.grade(Subject::Chemistry));
        class_globals::set_language_grade(self.grade(Subject::Language));
        class_globals::set_physical_grade(self.grade(Subject::Physical));
        class_globals::set_psychology_grade(self.grade(Subject::Psychology));

        player_globals::set_numbness(self.numbness);
        player_globals::set_seduction(self.seduction);
        player_globals::set_enlightenment(self.enlightenment);
        class_globals::set_bonus_study_points(self.study_points + self.bonus_points);
    }

    pub fn points(&self, subject: Subject) -> i32 {
        self.subjects[subject.array_index()]
    }

    pub fn grade(&self, subject: Subject) -> i32 {
        self.grades[subject.array_index()]
    }

    pub fn bonus(&self, subject: Subject) -> i32 {
        self.bonuses[subject.array_index()]
    }

    pub fn temp_points(&self, subject: Subject) -> i32 {
        self.temp[subject.array_index()]
    }

    /// `PortalScript.CheckForLateness`: number of late penalties (0..=4) for
    /// entering class at `hour_time`, assuming the teacher is present.
    pub fn late_penalties(hour_time: f32) -> i32 {
        if hour_time < 13.0 {
            if hour_time < 8.52 {
                0
            } else if hour_time < 10.0 {
                1
            } else if hour_time < 11.0 {
                2
            } else if hour_time < 12.0 {
                3
            } else {
                4
            }
        } else if hour_time < 13.52 {
            0
        } else if hour_time < 14.0 {
            1
        } else if hour_time < 14.5 {
            2
        } else if hour_time < 15.0 {
            3
        } else if hour_time < 15.5 {
            4
        } else {
            0
        }
    }

    /// Awards study points upon entering class (`PortalScript.cs` lines 456-460).
    pub fn attend_class(&mut self, panties_equipped: i32, late: i32) {
        self.study_points += if panties_equipped == 7 { 10 } else { 5 };
        self.study_points += self.bonus_points;
        self.bonus_points = 0;
        self.study_points -= late;
        self.starting_points = self.study_points;
    }

    /// Allocates one study point to `subject` (`ClassScript.AddStudyPoints`).
    pub fn add_study_point(&mut self, subject: Subject) -> bool {
        let idx = subject.array_index();
        if self.study_points > 0 && self.subjects[idx] + self.temp[idx] < 100 {
            self.temp[idx] += 1;
            self.study_points -= 1;
            true
        } else {
            false
        }
    }

    /// Returns one pending study point from `subject` (`ClassScript.SubtractStudyPoints`).
    pub fn subtract_study_point(&mut self, subject: Subject) -> bool {
        let idx = subject.array_index();
        if self.temp[idx] > 0 {
            self.temp[idx] -= 1;
            self.study_points += 1;
            true
        } else {
            false
        }
    }

    /// Normalized `[0.0, 1.0]` fill of rank bar `rank` (`1..=5`) in `ClassScript.UpdateBars`.
    pub fn bar_fill(&self, subject: Subject, rank: i32) -> f32 {
        let idx = subject.array_index();
        let threshold = (rank - 1) * 20;
        let total = self.subjects[idx] + self.temp[idx];
        if total > threshold {
            clamp01((total - threshold) as f32 / 20.0)
        } else {
            0.0
        }
    }

    pub fn all_grades_maxed(&self) -> bool {
        self.grades.iter().all(|&grade| grade == 5)
    }

    /// Whether pressing Confirm warns about unspent points (`ClassScript.Update` line 337).
    pub fn should_warn_unspent(&self) -> bool {
        self.study_points == self.starting_points && !self.all_grades_maxed()
    }

    /// Checks and applies at most one rank-up (`ClassScript.CheckForGradeUp`).
    pub fn check_next_grade_up(&mut self) -> Option<GradeUp> {
        for subject in Subject::ALL {
            let idx = subject.array_index();
            let points = self.subjects[idx];
            for rank in 1..=5 {
                let threshold = rank * 20;
                // ClassScript.cs line 753 uses `Physical == 100` rather than `>= 100`.
                let reached = if subject == Subject::Physical && rank == 5 {
                    points == threshold
                } else {
                    points >= threshold
                };
                if reached && self.grades[idx] < rank {
                    self.grades[idx] = rank;
                    return Some(GradeUp {
                        subject,
                        grade: rank,
                    });
                }
            }
        }
        None
    }

    /// Commits pending study points and collects every resulting rank-up in order
    /// (`ClassScript.ExitClass` followed by repeated `CheckForGradeUp` passes).
    pub fn exit_class(&mut self) -> Vec<GradeUp> {
        for idx in 0..5 {
            self.subjects[idx] += self.temp[idx];
            self.temp[idx] = 0;
        }
        let mut grade_ups = Vec::new();
        while let Some(up) = self.check_next_grade_up() {
            grade_ups.push(up);
        }
        grade_ups
    }

    /// `YandereScript.UpdateNumbness` sanity-loss multiplier.
    pub fn effective_numbness(&self, club: ClubType) -> f32 {
        let psych_idx = Subject::Psychology.array_index();
        let total =
            self.numbness + self.numbness_bonus + self.grades[psych_idx] + self.bonuses[psych_idx];
        let mut value = 1.0 - 0.1 * total as f32;
        if club == ClubType::Occult {
            value -= 0.5;
        }
        value
    }

    /// Applies or removes a gaming-club computer bonus (`ComputerGamesScript.cs` lines 233-341).
    /// Returns `false` if `subject_id` is outside `1..=11`.
    pub fn set_computer_game_benefit(&mut self, subject_id: i32, active: bool) -> bool {
        let bonus = i32::from(active);
        match subject_id {
            1 => self.bonuses[Subject::Biology.array_index()] = bonus,
            2 => self.bonuses[Subject::Chemistry.array_index()] = bonus,
            3 => self.bonuses[Subject::Language.array_index()] = bonus,
            // ComputerGamesScript swaps 4 and 5 relative to ClassScript.
            4 => self.bonuses[Subject::Psychology.array_index()] = bonus,
            5 => self.bonuses[Subject::Physical.array_index()] = bonus,
            6 => self.seduction_bonus = bonus,
            7 => self.numbness_bonus = bonus,
            8 => self.social_bonus = bonus,
            9 => self.stealth_bonus = bonus,
            10 => self.speed_bonus = bonus,
            11 => self.enlightenment_bonus = bonus,
            _ => return false,
        }
        true
    }

    /// Clears all temporary computer-game bonuses (`ComputerGamesScript.DeactivateAllBenefits`).
    pub fn clear_computer_game_benefits(&mut self) {
        self.bonuses = [0; 5];
        self.seduction_bonus = 0;
        self.numbness_bonus = 0;
        self.social_bonus = 0;
        self.stealth_bonus = 0;
        self.speed_bonus = 0;
        self.enlightenment_bonus = 0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{game_globals, prefs};

    #[test]
    fn late_penalties_match_portal_thresholds() {
        assert_eq!(ClassState::late_penalties(8.51), 0);
        assert_eq!(ClassState::late_penalties(8.52), 1);
        assert_eq!(ClassState::late_penalties(9.99), 1);
        assert_eq!(ClassState::late_penalties(10.0), 2);
        assert_eq!(ClassState::late_penalties(11.0), 3);
        assert_eq!(ClassState::late_penalties(12.0), 4);
        assert_eq!(ClassState::late_penalties(13.51), 0);
        assert_eq!(ClassState::late_penalties(13.52), 1);
        assert_eq!(ClassState::late_penalties(14.0), 2);
        assert_eq!(ClassState::late_penalties(14.5), 3);
        assert_eq!(ClassState::late_penalties(15.0), 4);
        assert_eq!(ClassState::late_penalties(15.5), 0);
    }

    #[test]
    fn attend_allocate_and_grade_up_flow() {
        let mut class = ClassState::new();
        class.subjects[Subject::Biology.array_index()] = 18;
        class.bonus_points = 3;
        class.attend_class(7, 2); // +10 + 3 - 2 = 11
        assert_eq!(class.study_points, 11);
        assert_eq!(class.starting_points, 11);
        assert_eq!(class.bonus_points, 0);
        assert!(class.should_warn_unspent());

        assert!(class.add_study_point(Subject::Biology));
        assert!(class.add_study_point(Subject::Biology));
        assert!(!class.should_warn_unspent());
        assert_eq!(class.bar_fill(Subject::Biology, 1), 1.0);
        assert_eq!(class.bar_fill(Subject::Biology, 2), 0.0);

        assert!(class.subtract_study_point(Subject::Biology));
        assert_eq!(class.temp_points(Subject::Biology), 1);
        assert!(class.add_study_point(Subject::Biology));

        let ups = class.exit_class();
        assert_eq!(
            ups,
            vec![GradeUp {
                subject: Subject::Biology,
                grade: 1
            }]
        );
        assert_eq!(class.points(Subject::Biology), 20);
        assert_eq!(class.grade(Subject::Biology), 1);
        assert_eq!(class.temp_points(Subject::Biology), 0);
    }

    #[test]
    fn preserves_physical_exact_100_quirk_and_caps_allocation_at_100() {
        let mut class = ClassState::new();
        class.subjects[Subject::Physical.array_index()] = 99;
        class.grades[Subject::Physical.array_index()] = 4;
        class.study_points = 5;

        assert!(class.add_study_point(Subject::Physical));
        assert!(!class.add_study_point(Subject::Physical));
        assert_eq!(
            class.exit_class(),
            vec![GradeUp {
                subject: Subject::Physical,
                grade: 5
            }]
        );

        let mut overshoot = ClassState::new();
        overshoot.subjects[Subject::Physical.array_index()] = 101;
        overshoot.grades[Subject::Physical.array_index()] = 4;
        assert_eq!(overshoot.check_next_grade_up(), None);
    }

    #[test]
    fn multi_rank_and_subject_grade_up_order_matches_original() {
        let mut class = ClassState::new();
        class.subjects[Subject::Biology.array_index()] = 45;
        class.subjects[Subject::Psychology.array_index()] = 25;

        assert_eq!(
            class.check_next_grade_up(),
            Some(GradeUp {
                subject: Subject::Biology,
                grade: 1
            })
        );
        assert_eq!(
            class.check_next_grade_up(),
            Some(GradeUp {
                subject: Subject::Biology,
                grade: 2
            })
        );
        assert_eq!(
            class.check_next_grade_up(),
            Some(GradeUp {
                subject: Subject::Psychology,
                grade: 1
            })
        );
        assert_eq!(class.check_next_grade_up(), None);
    }

    #[test]
    fn numbness_and_computer_game_benefits() {
        let mut class = ClassState::new();
        class.numbness = 2;
        class.grades[Subject::Psychology.array_index()] = 1;
        assert!(class.set_computer_game_benefit(4, true)); // PsychologyBonus
        assert!(class.set_computer_game_benefit(5, true)); // PhysicalBonus
        assert!(class.set_computer_game_benefit(7, true)); // NumbnessBonus
        assert!(!class.set_computer_game_benefit(12, true));
        assert_eq!(class.bonus(Subject::Psychology), 1);
        assert_eq!(class.bonus(Subject::Physical), 1);

        // 1.0 - 0.1 * (2 + 1 + 1 + 1) = 0.5
        assert!((class.effective_numbness(ClubType::None) - 0.5).abs() < 1e-6);
        assert!((class.effective_numbness(ClubType::Occult) - 0.0).abs() < 1e-6);

        class.clear_computer_game_benefits();
        assert!((class.effective_numbness(ClubType::None) - 0.7).abs() < 1e-6);
    }

    #[test]
    fn globals_round_trip() {
        prefs::reset();
        game_globals::set_profile(1);

        let mut class = ClassState::new();
        class.subjects = [22, 41, 60, 80, 100];
        class.grades = [1, 2, 3, 4, 5];
        class.study_points = 4;
        class.bonus_points = 2;
        class.seduction = 3;
        class.numbness = 1;
        class.enlightenment = 2;
        class.save_end_of_day_to_globals();

        let loaded = ClassState::load_from_globals();
        assert_eq!(loaded.subjects, [22, 41, 60, 80, 100]);
        assert_eq!(loaded.grades, [1, 2, 3, 4, 5]);
        assert_eq!(loaded.bonus_points, 6);
        assert_eq!(loaded.seduction, 3);
        assert_eq!(loaded.numbness, 1);
        assert_eq!(loaded.enlightenment, 2);
    }
}
