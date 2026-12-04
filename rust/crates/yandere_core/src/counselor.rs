//! Engine-independent port of `CounselorScript.cs`: student interrogation,
//! excuses/apologies/blaming delinquents, suspensions/expulsion, and rival
//! misconduct reports.

use serde::{Deserialize, Serialize};

use crate::enums::{RivalEliminationType, StudentWitnessType};
use crate::globals::{counselor_globals, student_globals};
use crate::math::Vector3;

/// The six offense categories recognized by `CounselorScript.UpdateInterrogation`.
#[repr(i32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum CrimeCategory {
    Blood = 1,
    Insanity = 2,
    Lewd = 3,
    Theft = 4,
    Trespassing = 5,
    Weaponry = 6,
}

impl CrimeCategory {
    pub const fn array_index(self) -> usize {
        (self as i32 - 1) as usize
    }

    /// Maps a witnessed offense to the counselor's `CrimeID` (`1..=6`).
    pub const fn from_witness_type(witnessed: StudentWitnessType) -> Option<Self> {
        use StudentWitnessType as W;
        Some(match witnessed {
            W::Blood | W::BloodAndInsanity => Self::Blood,
            W::Insanity
            | W::CleaningItem
            | W::HoldingBloodyClothing
            | W::Poisoning
            | W::Stalking => Self::Insanity,
            W::Lewd => Self::Lewd,
            W::Theft | W::Pickpocketing => Self::Theft,
            W::Trespassing => Self::Trespassing,
            W::Weapon | W::WeaponAndBlood | W::WeaponAndInsanity | W::WeaponAndBloodAndInsanity => {
                Self::Weaponry
            }
            _ => return None,
        })
    }
}

/// Player defense choice during interrogation (`CounselorScript` `Answer` 1..=6 or timeout).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum DefenseChoice {
    SilentTreatment,
    Excuse,
    Apology,
    Lie,
    BlameDelinquents,
    Flirt,
    Threaten,
}

/// Live delinquent gang availability (`Students[76..=80]`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DelinquentStatus {
    pub all_dead: bool,
    pub all_expelled: bool,
    pub active_count: u8,
}

impl DelinquentStatus {
    pub fn from_globals(active_count: u8) -> Self {
        let all_dead = (76..=80).all(student_globals::get_student_dead);
        let all_expelled = (76..=80).all(student_globals::get_student_expelled);
        Self {
            all_dead,
            all_expelled,
            active_count,
        }
    }
}

/// Immediate outcome of the player's defense (`CounselorScript` Phase 6).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DefenseOutcome {
    Silent,
    ExcuseAccepted,
    ExcuseRejected,
    ApologyAccepted,
    ApologyRejected,
    LieRejected,
    BlameAccepted {
        banned_weapons: bool,
        must_expel_delinquents: bool,
    },
    BlameRejectedAlreadyUsed,
    BlameRejectedDelinquentsDead,
    BlameRejectedDelinquentsExpelled,
    BlameRejectedDelinquentsGone,
    FlirtRejected,
    ThreatRejected,
}

/// Final interrogation consequence (`CounselorScript` Phases 7 and 11).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum InterrogationClosing {
    FreeToLeave,
    DelinquentsExpelled,
    Suspended {
        days: i32,
        expelled: bool,
        pending_rep_delta: f32,
    },
}

/// Rival misconduct slots (`1..=6`) in the counselor reporting menu.
#[repr(i32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum MisconductReport {
    Slot1 = 1,
    Slot2 = 2,
    Slot3 = 3,
    Slot4 = 4,
    Slot5 = 5,
    Narcotics = 6,
}

impl MisconductReport {
    pub const fn array_index(self) -> usize {
        (self as i32 - 1) as usize
    }
}

/// Outcome of the counselor lecturing the rival (`CounselorScript` Phases 5 & 8).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RivalLectureResult {
    pub new_expel_progress: i32,
    pub elimination: Option<RivalEliminationType>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CounselorHighlight {
    pub narcotics_window_active: bool,
    pub local_position: Vector3,
}

/// Port of `CounselorScript.UpdateHighlight` (0x0600147c).
pub fn update_highlight(selected: &mut i32, current_position: Vector3) -> CounselorHighlight {
    if *selected < 1 {
        *selected = 7;
    } else if *selected > 7 {
        *selected = 1;
    }
    CounselorHighlight {
        narcotics_window_active: *selected == 6,
        local_position: Vector3::new(
            current_position.x,
            200.0 - 50.0 * *selected as f32,
            current_position.z,
        ),
    }
}

/// Port of `CounselorScript.SilenceClips` (0x06001484). Clip references are
/// opaque engine handles; the original replaces indices 0 through 10.
pub fn silence_clips(clips: &mut [Option<usize>], longest_silence: Option<usize>) {
    for clip in clips.iter_mut().take(11) {
        *clip = longest_silence;
    }
}

/// Port of `CounselorScript.SpawnDelinquents` (0x06001485). The returned IDs
/// are the existing students whose `Spawned` flag an engine adapter must set.
pub fn spawn_delinquents(students: &[Option<usize>]) -> Vec<usize> {
    (76usize..=80)
        .filter(|id| matches!(students.get(*id - 1), Some(Some(_))))
        .collect()
}

/// Persistent and session state for `CounselorScript`.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct CounselorState {
    pub counselor_punishments: i32,
    pub counselor_visits: i32,
    pub counselor_tape: i32,
    pub visits: [i32; 6],
    pub excuses_used: [i32; 6],
    pub blames_used: [i32; 6],
    pub apologies_used: i32,
    pub weapons_banned: i32,
    pub delinquent_punishments: i32,
    pub reported: [bool; 6],
    pub rival_expel_progress: i32,
    pub patience: i32,
    pub must_expel_delinquents: bool,
    pub expelled_delinquents: bool,
    pub sent_home: bool,
    pub expelled: bool,
}

impl CounselorState {
    pub fn new() -> Self {
        Self::default()
    }

    /// Port of `CounselorScript.LoadExcusesUsed` (0x06001481).
    pub fn load_excuses_used(&mut self) {
        self.excuses_used = [
            counselor_globals::blood_excuse_used(),
            counselor_globals::insanity_excuse_used(),
            counselor_globals::lewd_excuse_used(),
            counselor_globals::theft_excuse_used(),
            counselor_globals::trespass_excuse_used(),
            counselor_globals::weapon_excuse_used(),
        ];
    }

    /// Port of `CounselorScript.SaveExcusesUsed` (0x06001480).
    pub fn save_excuses_used(&self) {
        counselor_globals::set_blood_excuse_used(self.excuses_used[0]);
        counselor_globals::set_insanity_excuse_used(self.excuses_used[1]);
        counselor_globals::set_lewd_excuse_used(self.excuses_used[2]);
        counselor_globals::set_theft_excuse_used(self.excuses_used[3]);
        counselor_globals::set_trespass_excuse_used(self.excuses_used[4]);
        counselor_globals::set_weapon_excuse_used(self.excuses_used[5]);
    }

    pub fn load_from_globals() -> Self {
        Self {
            counselor_punishments: counselor_globals::counselor_punishments(),
            counselor_visits: counselor_globals::counselor_visits(),
            counselor_tape: counselor_globals::counselor_tape(),
            visits: [
                counselor_globals::blood_visits(),
                counselor_globals::insanity_visits(),
                counselor_globals::lewd_visits(),
                counselor_globals::theft_visits(),
                counselor_globals::trespass_visits(),
                counselor_globals::weapon_visits(),
            ],
            excuses_used: [
                counselor_globals::blood_excuse_used(),
                counselor_globals::insanity_excuse_used(),
                counselor_globals::lewd_excuse_used(),
                counselor_globals::theft_excuse_used(),
                counselor_globals::trespass_excuse_used(),
                counselor_globals::weapon_excuse_used(),
            ],
            blames_used: [
                counselor_globals::blood_blame_used(),
                counselor_globals::insanity_blame_used(),
                counselor_globals::lewd_blame_used(),
                counselor_globals::theft_blame_used(),
                counselor_globals::trespass_blame_used(),
                counselor_globals::weapon_blame_used(),
            ],
            apologies_used: counselor_globals::apologies_used(),
            weapons_banned: counselor_globals::weapons_banned(),
            delinquent_punishments: counselor_globals::delinquent_punishments(),
            reported: [
                counselor_globals::reported_alcohol(),
                counselor_globals::reported_condoms(),
                counselor_globals::reported_cigarettes(),
                counselor_globals::reported_theft(),
                counselor_globals::reported_cheating(),
                false,
            ],
            rival_expel_progress: student_globals::expel_progress(),
            patience: 0,
            must_expel_delinquents: false,
            expelled_delinquents: false,
            sent_home: false,
            expelled: false,
        }
    }

    /// Port of `CounselorScript.SaveCounselorData` (0x06001482).
    pub fn save_counselor_data(&self) {
        counselor_globals::set_counselor_punishments(self.counselor_punishments);
        counselor_globals::set_counselor_visits(self.counselor_visits);
        counselor_globals::set_counselor_tape(self.counselor_tape);
        counselor_globals::set_blood_visits(self.visits[0]);
        counselor_globals::set_insanity_visits(self.visits[1]);
        counselor_globals::set_lewd_visits(self.visits[2]);
        counselor_globals::set_theft_visits(self.visits[3]);
        counselor_globals::set_trespass_visits(self.visits[4]);
        counselor_globals::set_weapon_visits(self.visits[5]);
        counselor_globals::set_blood_blame_used(self.blames_used[0]);
        counselor_globals::set_insanity_blame_used(self.blames_used[1]);
        counselor_globals::set_lewd_blame_used(self.blames_used[2]);
        counselor_globals::set_theft_blame_used(self.blames_used[3]);
        counselor_globals::set_trespass_blame_used(self.blames_used[4]);
        counselor_globals::set_weapon_blame_used(self.blames_used[5]);
        counselor_globals::set_apologies_used(self.apologies_used);
        counselor_globals::set_weapons_banned(self.weapons_banned);
        counselor_globals::set_delinquent_punishments(self.delinquent_punishments);
    }

    /// Composite persistence used by the existing end-of-day port. The exact
    /// CIL routes remain available as `save_counselor_data` and
    /// `save_excuses_used`; reports and rival progress are saved separately.
    pub fn save_to_globals(&self) {
        counselor_globals::set_counselor_punishments(self.counselor_punishments);
        counselor_globals::set_counselor_visits(self.counselor_visits);
        counselor_globals::set_counselor_tape(self.counselor_tape);

        counselor_globals::set_blood_visits(self.visits[0]);
        counselor_globals::set_insanity_visits(self.visits[1]);
        counselor_globals::set_lewd_visits(self.visits[2]);
        counselor_globals::set_theft_visits(self.visits[3]);
        counselor_globals::set_trespass_visits(self.visits[4]);
        counselor_globals::set_weapon_visits(self.visits[5]);

        counselor_globals::set_blood_excuse_used(self.excuses_used[0]);
        counselor_globals::set_insanity_excuse_used(self.excuses_used[1]);
        counselor_globals::set_lewd_excuse_used(self.excuses_used[2]);
        counselor_globals::set_theft_excuse_used(self.excuses_used[3]);
        counselor_globals::set_trespass_excuse_used(self.excuses_used[4]);
        counselor_globals::set_weapon_excuse_used(self.excuses_used[5]);

        counselor_globals::set_blood_blame_used(self.blames_used[0]);
        counselor_globals::set_insanity_blame_used(self.blames_used[1]);
        counselor_globals::set_lewd_blame_used(self.blames_used[2]);
        counselor_globals::set_theft_blame_used(self.blames_used[3]);
        counselor_globals::set_trespass_blame_used(self.blames_used[4]);
        counselor_globals::set_weapon_blame_used(self.blames_used[5]);

        counselor_globals::set_apologies_used(self.apologies_used);
        counselor_globals::set_weapons_banned(self.weapons_banned);
        counselor_globals::set_delinquent_punishments(self.delinquent_punishments);

        counselor_globals::set_reported_alcohol(self.reported[0]);
        counselor_globals::set_reported_condoms(self.reported[1]);
        counselor_globals::set_reported_cigarettes(self.reported[2]);
        counselor_globals::set_reported_theft(self.reported[3]);
        counselor_globals::set_reported_cheating(self.reported[4]);
        student_globals::set_expel_progress(self.rival_expel_progress);
    }

    /// Persists delinquent expulsion into `StudentGlobals` (`CounselorScript.ExpelStudents`).
    pub fn expel_students_in_globals(&self) {
        if self.expelled_delinquents {
            for id in 76..=80 {
                student_globals::set_student_expelled(id, true);
            }
        }
    }

    pub fn can_blame_delinquents(&self) -> bool {
        self.counselor_tape != 0
    }

    /// Initializes patience and visit counters at the start of an interrogation
    /// (`CounselorScript.UpdateInterrogation` Phases 0 & 2).
    pub fn begin_interrogation(&mut self, crime: StudentWitnessType) -> Option<CrimeCategory> {
        self.patience = 0;
        self.patience = (self.patience - self.counselor_punishments).max(-6);
        if self.counselor_visits < 3 {
            self.counselor_visits += 1;
        }
        let category = CrimeCategory::from_witness_type(crime)?;
        let idx = category.array_index();
        if self.visits[idx] < 2 {
            self.visits[idx] += 1;
        }
        Some(category)
    }

    /// Resolves the player's chosen defense (`CounselorScript` Phases 5 & 6).
    pub fn resolve_defense(
        &mut self,
        crime: CrimeCategory,
        choice: DefenseChoice,
        delinquents: DelinquentStatus,
    ) -> DefenseOutcome {
        let idx = crime.array_index();
        let outcome = match choice {
            DefenseChoice::SilentTreatment => {
                self.patience -= 1;
                DefenseOutcome::Silent
            }
            DefenseChoice::Excuse => {
                // Phase 5 increments the counter before Phase 6 tests `> 1`.
                self.excuses_used[idx] += 1;
                if self.excuses_used[idx] <= 1 {
                    self.patience = 1;
                    DefenseOutcome::ExcuseAccepted
                } else {
                    self.patience -= 1;
                    DefenseOutcome::ExcuseRejected
                }
            }
            DefenseChoice::Apology => {
                self.apologies_used += 1;
                if self.apologies_used == 1 {
                    self.patience = 1;
                    DefenseOutcome::ApologyAccepted
                } else {
                    self.patience -= 1;
                    DefenseOutcome::ApologyRejected
                }
            }
            DefenseChoice::Lie => {
                self.patience -= 1;
                DefenseOutcome::LieRejected
            }
            DefenseChoice::BlameDelinquents => {
                if delinquents.all_dead {
                    self.patience -= 1;
                    DefenseOutcome::BlameRejectedDelinquentsDead
                } else if delinquents.all_expelled {
                    self.patience -= 1;
                    DefenseOutcome::BlameRejectedDelinquentsExpelled
                } else if delinquents.active_count == 0 {
                    self.patience -= 1;
                    DefenseOutcome::BlameRejectedDelinquentsGone
                } else if self.blames_used[idx] > 1 {
                    self.patience -= 1;
                    DefenseOutcome::BlameRejectedAlreadyUsed
                } else {
                    let banned_weapons = crime == CrimeCategory::Blood;
                    if banned_weapons {
                        self.weapons_banned += 1;
                    }
                    self.patience = 1;
                    self.delinquent_punishments += 1;
                    self.blames_used[idx] += 1;
                    if self.delinquent_punishments > 5 {
                        self.must_expel_delinquents = true;
                    }
                    DefenseOutcome::BlameAccepted {
                        banned_weapons,
                        must_expel_delinquents: self.must_expel_delinquents,
                    }
                }
            }
            DefenseChoice::Flirt => {
                self.patience -= 1;
                DefenseOutcome::FlirtRejected
            }
            DefenseChoice::Threaten => {
                self.patience = -6;
                DefenseOutcome::ThreatRejected
            }
        };
        if self.patience < -6 {
            self.patience = -6;
        }
        outcome
    }

    /// Applies the closing decision after `resolve_defense` (`CounselorScript` Phases 7 & 11).
    pub fn finish_interrogation(&mut self) -> InterrogationClosing {
        if self.patience < 0 {
            let days = self.patience.abs();
            self.sent_home = true;
            self.counselor_punishments += 1;
            if self.patience == -6 {
                self.expelled = true;
            }
            InterrogationClosing::Suspended {
                days,
                expelled: self.expelled,
                pending_rep_delta: -10.0,
            }
        } else if self.must_expel_delinquents {
            self.must_expel_delinquents = false;
            self.expelled_delinquents = true;
            InterrogationClosing::DelinquentsExpelled
        } else {
            InterrogationClosing::FreeToLeave
        }
    }

    /// Records a rival misconduct report (`CounselorScript` lines 660-721).
    pub fn report_rival_misconduct(&mut self, report: MisconductReport) -> bool {
        let idx = report.array_index();
        if report != MisconductReport::Narcotics && self.reported[idx] {
            return false;
        }
        self.reported[idx] = true;
        true
    }

    /// Advances rival expulsion progress during the end-of-day lecture (`CounselorScript` lines 823-909).
    pub fn resolve_rival_lecture(
        &mut self,
        already_expelled_or_kidnapped: bool,
        rival_sent_home: bool,
    ) -> RivalLectureResult {
        let reported_narcotics = self.reported[MisconductReport::Narcotics.array_index()];
        if self.rival_expel_progress < 5 {
            if reported_narcotics {
                self.rival_expel_progress = 5;
            } else {
                self.rival_expel_progress += 1;
            }
        }
        let elimination = if (self.rival_expel_progress == 5 && !already_expelled_or_kidnapped)
            || rival_sent_home
        {
            Some(if reported_narcotics {
                RivalEliminationType::Arrested
            } else {
                RivalEliminationType::Expelled
            })
        } else {
            None
        };
        RivalLectureResult {
            new_expel_progress: self.rival_expel_progress,
            elimination,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{game_globals, prefs};

    #[test]
    fn witness_mapping_and_excuse_apology_rules() {
        let mut counselor = CounselorState::new();
        assert_eq!(
            counselor.begin_interrogation(StudentWitnessType::CleaningItem),
            Some(CrimeCategory::Insanity)
        );
        // First excuse for Insanity succeeds; second fails.
        assert_eq!(
            counselor.resolve_defense(
                CrimeCategory::Insanity,
                DefenseChoice::Excuse,
                DelinquentStatus::default()
            ),
            DefenseOutcome::ExcuseAccepted
        );
        assert_eq!(
            counselor.finish_interrogation(),
            InterrogationClosing::FreeToLeave
        );

        assert_eq!(
            counselor.begin_interrogation(StudentWitnessType::Stalking),
            Some(CrimeCategory::Insanity)
        );
        assert_eq!(
            counselor.resolve_defense(
                CrimeCategory::Insanity,
                DefenseChoice::Excuse,
                DelinquentStatus::default()
            ),
            DefenseOutcome::ExcuseRejected
        );
        // Patience started at 0 - 0 = 0, -1 -> -1 => 1-day suspension.
        assert_eq!(
            counselor.finish_interrogation(),
            InterrogationClosing::Suspended {
                days: 1,
                expelled: false,
                pending_rep_delta: -10.0,
            }
        );

        // Next visit starts at patience = -1 due to 1 prior punishment; apology saves once.
        assert_eq!(
            counselor.begin_interrogation(StudentWitnessType::Theft),
            Some(CrimeCategory::Theft)
        );
        assert_eq!(counselor.patience, -1);
        assert_eq!(
            counselor.resolve_defense(
                CrimeCategory::Theft,
                DefenseChoice::Apology,
                DelinquentStatus::default()
            ),
            DefenseOutcome::ApologyAccepted
        );
    }

    #[test]
    fn blaming_delinquents_six_times_expels_gang_and_bans_weapons() {
        let mut counselor = CounselorState::new();
        let active = DelinquentStatus {
            all_dead: false,
            all_expelled: false,
            active_count: 5,
        };
        // Note: `blames_used[idx] > 1` rejects on the 3rd blame for the same crime
        // (0 -> 1 -> 2 -> rejected).
        for (i, crime) in [
            CrimeCategory::Blood,
            CrimeCategory::Blood,
            CrimeCategory::Theft,
            CrimeCategory::Theft,
            CrimeCategory::Lewd,
            CrimeCategory::Lewd,
        ]
        .into_iter()
        .enumerate()
        {
            counselor.begin_interrogation(StudentWitnessType::Blood);
            let expected_expel = i == 5;
            assert_eq!(
                counselor.resolve_defense(crime, DefenseChoice::BlameDelinquents, active),
                DefenseOutcome::BlameAccepted {
                    banned_weapons: crime == CrimeCategory::Blood,
                    must_expel_delinquents: expected_expel,
                }
            );
        }
        assert_eq!(counselor.weapons_banned, 2);
        assert_eq!(
            counselor.finish_interrogation(),
            InterrogationClosing::DelinquentsExpelled
        );

        // Third blame on Blood is rejected.
        assert_eq!(
            counselor.resolve_defense(
                CrimeCategory::Blood,
                DefenseChoice::BlameDelinquents,
                active
            ),
            DefenseOutcome::BlameRejectedAlreadyUsed
        );
    }

    #[test]
    fn threaten_triggers_immediate_expulsion_and_narcotics_arrests_rival() {
        let mut counselor = CounselorState::new();
        counselor.begin_interrogation(StudentWitnessType::Weapon);
        assert_eq!(
            counselor.resolve_defense(
                CrimeCategory::Weaponry,
                DefenseChoice::Threaten,
                DelinquentStatus::default()
            ),
            DefenseOutcome::ThreatRejected
        );
        assert_eq!(
            counselor.finish_interrogation(),
            InterrogationClosing::Suspended {
                days: 6,
                expelled: true,
                pending_rep_delta: -10.0,
            }
        );

        assert!(counselor.report_rival_misconduct(MisconductReport::Narcotics));
        assert_eq!(
            counselor.resolve_rival_lecture(false, false),
            RivalLectureResult {
                new_expel_progress: 5,
                elimination: Some(RivalEliminationType::Arrested),
            }
        );
    }

    #[test]
    fn globals_round_trip() {
        prefs::reset();
        game_globals::set_profile(1);

        let mut counselor = CounselorState::new();
        counselor.counselor_tape = 1;
        counselor.begin_interrogation(StudentWitnessType::Pickpocketing);
        counselor.resolve_defense(
            CrimeCategory::Theft,
            DefenseChoice::BlameDelinquents,
            DelinquentStatus::from_globals(5),
        );
        counselor.delinquent_punishments = 6;
        counselor.must_expel_delinquents = true;
        assert_eq!(
            counselor.finish_interrogation(),
            InterrogationClosing::DelinquentsExpelled
        );
        counselor.report_rival_misconduct(MisconductReport::Slot1);
        counselor.resolve_rival_lecture(false, false);
        counselor.save_to_globals();
        counselor.expel_students_in_globals();

        let loaded = CounselorState::load_from_globals();
        assert_eq!(loaded.counselor_tape, 1);
        assert_eq!(loaded.visits[CrimeCategory::Theft.array_index()], 1);
        assert_eq!(loaded.blames_used[CrimeCategory::Theft.array_index()], 1);
        assert_eq!(loaded.rival_expel_progress, 1);
        assert!(loaded.reported[0]);
        assert!(DelinquentStatus::from_globals(0).all_expelled);
    }
}
