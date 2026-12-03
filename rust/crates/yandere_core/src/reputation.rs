//! Engine-independent port of `ReputationScript.cs`, `StatsScript` reputation
//! band classification, and `StudentScript` witness reputation penalty &
//! chameleon disguise checks.

use serde::{Deserialize, Serialize};

use crate::enums::{ClubType, PersonaType, StudentWitnessType, YanderePersonaType};
use crate::globals::player_globals;

/// Reputation tiers reported by `StatsScript` (`High` / `Neutral` / `Low`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ReputationBand {
    High,
    Neutral,
    Low,
}

/// Classifies reputation according to `StatsScript.Start` (`+-33.33333f`).
pub fn classify_reputation(reputation: f32) -> ReputationBand {
    if reputation > 33.33333_f32 {
        ReputationBand::High
    } else if reputation < -33.33333_f32 {
        ReputationBand::Low
    } else {
        ReputationBand::Neutral
    }
}

/// Result of flushing `pending_rep` in [`ReputationState::update_rep`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RepUpdate {
    /// `false` in Mission Mode, where `UpdateRep` returns early.
    pub applied: bool,
    /// `true` when `reputation <= -100.0`, triggering `Portal.EndDay()`.
    pub end_day: bool,
}

/// Result of [`ReputationState::update_pending_rep_label`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PendingLabelUpdate {
    pub enabled: bool,
    pub show_tutorial_hint: bool,
    pub text: String,
}

/// Port of `ReputationScript.cs`.
///
/// In `SchoolScene`, `Phase` is serialized as `1` (matching `CheckedRep = 1`)
/// and advances at `8.5`, `13.5`, and `18.0` hours.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ReputationState {
    pub reputation: f32,
    pub pending_rep: f32,
    pub previous_rep: f32,
    pub checked_rep: i32,
    pub phase: i32,
    pub mission_mode: bool,
}

impl ReputationState {
    pub fn new(reputation: f32, mission_mode: bool) -> Self {
        Self {
            reputation,
            pending_rep: 0.0,
            previous_rep: 0.0,
            checked_rep: 1,
            phase: 1,
            mission_mode,
        }
    }

    pub fn load_from_globals(mission_mode: bool) -> Self {
        Self::new(player_globals::reputation(), mission_mode)
    }

    pub fn save_to_globals(&self) {
        player_globals::set_reputation(self.reputation);
    }

    /// Advances `phase` by at most one step per tick, matching the `switch (Phase)`
    /// in `ReputationScript.Update`. Returns `true` when entering phase 4
    /// (`"REP WILL UPDATE AFTER SCHOOL"`).
    pub fn advance_phase(&mut self, hour_time: f32) -> bool {
        match self.phase {
            1 if hour_time > 8.5 => {
                self.phase = 2;
                false
            }
            2 if hour_time > 13.5 => {
                self.phase = 3;
                false
            }
            3 if hour_time > 18.0 => {
                self.phase = 4;
                true
            }
            _ => false,
        }
    }

    /// `CheckedRep < Phase && !blocked` (`ReputationScript.Update` line 78).
    pub fn should_update_rep(&self, blocked: bool) -> bool {
        self.checked_rep < self.phase && !blocked
    }

    /// Applies `pending_rep` to `reputation`, clamps the upper bound by club,
    /// and advances `checked_rep` (`ReputationScript.UpdateRep`).
    pub fn update_rep(&mut self, yandere_club: ClubType) -> RepUpdate {
        if self.mission_mode {
            return RepUpdate {
                applied: false,
                end_day: false,
            };
        }
        self.reputation += self.pending_rep;
        self.pending_rep = 0.0;
        self.checked_rep += 1;

        let max_rep = if yandere_club == ClubType::Delinquent {
            -33.33333_f32
        } else {
            100.0_f32
        };
        if self.reputation > max_rep {
            self.reputation = max_rep;
        }
        RepUpdate {
            applied: true,
            end_day: self.reputation <= -100.0_f32,
        }
    }

    pub fn rep_label(&self) -> String {
        format!("REPUTATION: {:.1}", self.reputation)
    }

    /// Formats the pending reputation label and updates `previous_rep`
    /// (`ReputationScript.UpdatePendingRepLabel` / Mission Mode branch).
    pub fn update_pending_rep_label(&mut self) -> PendingLabelUpdate {
        if self.mission_mode {
            let text = if self.pending_rep < 0.0 {
                format!("{:.1}", 0.0_f32 - self.pending_rep)
            } else {
                String::new()
            };
            return PendingLabelUpdate {
                enabled: false,
                show_tutorial_hint: false,
                text,
            };
        }
        self.previous_rep = self.pending_rep;
        if self.pending_rep > 0.0 {
            PendingLabelUpdate {
                enabled: true,
                show_tutorial_hint: false,
                text: format!("+{:.1}", self.pending_rep),
            }
        } else if self.pending_rep < 0.0 {
            PendingLabelUpdate {
                enabled: true,
                show_tutorial_hint: true,
                text: format!("{:.1}", self.pending_rep),
            }
        } else {
            PendingLabelUpdate {
                enabled: false,
                show_tutorial_hint: false,
                text: String::new(),
            }
        }
    }

    /// Clamped X coordinates `[-980.0, -680.0]` for `(CurrentRepMarker, PendingRepMarker)`.
    pub fn marker_targets(&self) -> (f32, f32) {
        let current = (-830.0_f32 + self.reputation * 1.5_f32).clamp(-980.0, -680.0);
        let pending_raw = if self.mission_mode {
            -980.0_f32 + self.pending_rep * -3.0_f32
        } else {
            current + self.pending_rep * 1.5_f32
        };
        (current, pending_raw.clamp(-980.0, -680.0))
    }
}

/// Inputs to `StudentScript.ChameleonCheck`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ChameleonContext {
    pub yandere_persona: YanderePersonaType,
    pub student_persona: PersonaType,
    pub student_club: ClubType,
    pub student_id: i32,
    pub student_shy: bool,
    pub eighties: bool,
    pub custom_mode: bool,
    pub matching_idle_anim: bool,
    pub matching_custom_anim_set: bool,
}

/// Port of `StudentScript.ChameleonCheck` (lines 24872-24888).
pub fn is_chameleon_disguised(ctx: &ChameleonContext) -> bool {
    if ctx.matching_idle_anim || (ctx.custom_mode && ctx.matching_custom_anim_set) {
        return true;
    }

    let eighties_student_20 = ctx.eighties && !ctx.custom_mode && ctx.student_id == 20;
    match ctx.yandere_persona {
        YanderePersonaType::Scholarly => matches!(
            (ctx.student_persona, ctx.student_club),
            (PersonaType::TeachersPet, _) | (_, ClubType::Science | ClubType::Art)
        ),
        YanderePersonaType::Chill => matches!(
            (ctx.student_persona, ctx.student_club),
            (PersonaType::SocialButterfly, _) | (_, ClubType::Photography | ClubType::Gaming)
        ),
        YanderePersonaType::Confident => matches!(
            (ctx.student_persona, ctx.student_club),
            (PersonaType::Heroic, _) | (_, ClubType::MartialArts)
        ),
        YanderePersonaType::Elegant => ctx.student_club == ClubType::Drama,
        YanderePersonaType::Girly => matches!(
            (ctx.student_persona, ctx.student_club),
            (PersonaType::SocialButterfly, _) | (_, ClubType::Cooking)
        ),
        YanderePersonaType::Graceful => ctx.student_club == ClubType::Gardening,
        YanderePersonaType::Haughty => ctx.student_club == ClubType::Bully,
        YanderePersonaType::Lively => matches!(
            (ctx.student_persona, ctx.student_club),
            (PersonaType::SocialButterfly, _) | (_, ClubType::LightMusic | ClubType::Sports)
        ),
        YanderePersonaType::Shy => {
            ctx.student_shy
                || matches!(
                    (ctx.student_persona, ctx.student_club),
                    (PersonaType::Loner, _) | (_, ClubType::Occult)
                )
        }
        YanderePersonaType::Tough => matches!(
            (ctx.student_persona, ctx.student_club),
            (PersonaType::Spiteful, _) | (_, ClubType::Delinquent)
        ),
        YanderePersonaType::Strict => eighties_student_20,
        _ => false,
    }
}

/// Inputs to `StudentScript.CalculateReputationPenalty` and its callers.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WitnessPenaltyInput {
    pub base_rep_loss: f32,
    pub paranoia: f32,
    pub player_reputation: f32,
    pub panties_equipped: i32,
    pub seduction_total: i32,
    pub social_bonus: i32,
    pub student_male: bool,
    pub student_friend: bool,
    pub student_club: ClubType,
    pub witnessed: StudentWitnessType,
    pub yandere_persona: YanderePersonaType,
    pub chameleon: bool,
}

/// Output of `StudentScript.CalculateReputationPenalty` plus caller application.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WitnessPenaltyResult {
    pub rep_deduction: f32,
    pub effective_rep_loss: f32,
    pub pending_rep_delta: f32,
}

/// Computes reputation loss for one witness observation, preserving the
/// `RepDeduction >= 0f` guard from `StudentScript` / `ShutterScript`.
pub fn calculate_witness_penalty(input: &WitnessPenaltyInput) -> WitnessPenaltyResult {
    let mut rep_loss = input.base_rep_loss;
    let mut rep_deduction = 0.0_f32;

    if (input.student_male && input.seduction_total > 2) || input.seduction_total > 4 {
        rep_deduction += rep_loss * 0.2_f32;
    }
    if input.player_reputation < -33.33333_f32 {
        rep_deduction -= rep_loss * 0.2_f32;
    }
    if input.player_reputation > 33.33333_f32 {
        rep_deduction += rep_loss * 0.2_f32;
    }
    if input.student_friend {
        rep_deduction += rep_loss * 0.2_f32;
    }
    if input.panties_equipped == 1 {
        rep_deduction += rep_loss * 0.2_f32;
    }
    if input.social_bonus > 0 {
        rep_deduction += rep_loss * 0.2_f32;
    }

    if input.chameleon {
        rep_loss *= 0.5_f32;
    }
    if input.yandere_persona == YanderePersonaType::Aggressive {
        rep_loss *= 2.0_f32;
    }
    if input.student_club == ClubType::Bully {
        rep_loss *= 2.0_f32;
    }
    if input.witnessed == StudentWitnessType::CleaningItem {
        rep_loss *= 0.5_f32;
    }
    if input.student_club == ClubType::Delinquent {
        rep_deduction = 0.0_f32;
        rep_loss = 0.0_f32;
    }

    let effective_rep_loss = if rep_deduction >= 0.0_f32 {
        rep_loss - rep_deduction
    } else {
        rep_loss
    };
    WitnessPenaltyResult {
        rep_deduction,
        effective_rep_loss,
        pending_rep_delta: -(effective_rep_loss * input.paranoia),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{game_globals, prefs};

    #[test]
    fn band_classification_thresholds() {
        assert_eq!(classify_reputation(33.33333), ReputationBand::Neutral);
        assert_eq!(
            classify_reputation(33.33333_f32.next_up()),
            ReputationBand::High
        );
        assert_eq!(classify_reputation(-33.33333), ReputationBand::Neutral);
        assert_eq!(
            classify_reputation((-33.33333_f32).next_down()),
            ReputationBand::Low
        );
    }

    #[test]
    fn phase_progression_and_club_clamps() {
        let mut rep = ReputationState::new(0.0, false);
        assert!(!rep.advance_phase(8.5));
        assert!(!rep.should_update_rep(false));

        assert!(!rep.advance_phase(8.51));
        assert_eq!(rep.phase, 2);
        assert!(rep.should_update_rep(false));
        assert!(!rep.should_update_rep(true));

        rep.pending_rep = 120.0;
        assert_eq!(
            rep.update_rep(ClubType::None),
            RepUpdate {
                applied: true,
                end_day: false
            }
        );
        assert_eq!(rep.reputation, 100.0);
        assert_eq!(rep.pending_rep, 0.0);
        assert_eq!(rep.checked_rep, 2);

        // Delinquent club caps positive reputation at -33.33333.
        rep.pending_rep = 0.0;
        assert_eq!(
            rep.update_rep(ClubType::Delinquent),
            RepUpdate {
                applied: true,
                end_day: false
            }
        );
        assert_eq!(rep.reputation, -33.33333_f32);

        // Dropping to or below -100 triggers end of day.
        rep.pending_rep = -70.0;
        assert_eq!(
            rep.update_rep(ClubType::None),
            RepUpdate {
                applied: true,
                end_day: true
            }
        );
        assert!(rep.reputation <= -100.0);
    }

    #[test]
    fn mission_mode_skips_update_and_formats_markers() {
        let mut rep = ReputationState::new(10.0, true);
        rep.pending_rep = -15.0;
        assert_eq!(
            rep.update_rep(ClubType::None),
            RepUpdate {
                applied: false,
                end_day: false
            }
        );
        assert_eq!(rep.reputation, 10.0);

        let label = rep.update_pending_rep_label();
        assert_eq!(label.text, "15.0");
        assert!(!label.enabled);

        assert_eq!(rep.marker_targets(), (-815.0, -935.0));
    }

    #[test]
    fn witness_penalty_preserves_negative_deduction_guard_and_multipliers() {
        let base = WitnessPenaltyInput {
            base_rep_loss: 10.0,
            paranoia: 1.5,
            player_reputation: -50.0,
            panties_equipped: 0,
            seduction_total: 0,
            social_bonus: 0,
            student_male: false,
            student_friend: false,
            student_club: ClubType::None,
            witnessed: StudentWitnessType::Blood,
            yandere_persona: YanderePersonaType::Emotionless,
            chameleon: false,
        };
        // Low rep gives rep_deduction = -2.0; guard skips subtraction, so loss stays 10.0.
        let low_only = calculate_witness_penalty(&base);
        assert_eq!(low_only.rep_deduction, -2.0);
        assert_eq!(low_only.effective_rep_loss, 10.0);
        assert_eq!(low_only.pending_rep_delta, -15.0);

        // Adding friend (+2.0) brings rep_deduction to 0.0; chameleon + bully cancel out (*0.5 *2.0).
        let combined = calculate_witness_penalty(&WitnessPenaltyInput {
            student_friend: true,
            student_club: ClubType::Bully,
            chameleon: true,
            ..base
        });
        assert_eq!(combined.rep_deduction, 0.0);
        assert_eq!(combined.effective_rep_loss, 10.0);

        // Delinquent witnesses apply zero loss.
        let delinquent = calculate_witness_penalty(&WitnessPenaltyInput {
            student_club: ClubType::Delinquent,
            ..base
        });
        assert_eq!(delinquent.effective_rep_loss, 0.0);
        assert_eq!(delinquent.pending_rep_delta, 0.0);
    }

    #[test]
    fn chameleon_disguise_checks_personas_clubs_and_eighties_special_case() {
        let base = ChameleonContext {
            yandere_persona: YanderePersonaType::Emotionless,
            student_persona: PersonaType::Loner,
            student_club: ClubType::None,
            student_id: 20,
            student_shy: false,
            eighties: true,
            custom_mode: false,
            matching_idle_anim: false,
            matching_custom_anim_set: false,
        };
        assert!(!is_chameleon_disguised(&base));
        assert!(is_chameleon_disguised(&ChameleonContext {
            yandere_persona: YanderePersonaType::Strict,
            ..base
        }));
        assert!(!is_chameleon_disguised(&ChameleonContext {
            yandere_persona: YanderePersonaType::Strict,
            custom_mode: true,
            ..base
        }));
        assert!(is_chameleon_disguised(&ChameleonContext {
            yandere_persona: YanderePersonaType::Scholarly,
            student_club: ClubType::Science,
            ..base
        }));
    }

    #[test]
    fn globals_round_trip() {
        prefs::reset();
        game_globals::set_profile(2);
        let mut rep = ReputationState::new(25.5, false);
        rep.pending_rep = 10.0;
        rep.update_rep(ClubType::None);
        rep.save_to_globals();

        let loaded = ReputationState::load_from_globals(false);
        assert_eq!(loaded.reputation, 35.5);
    }
}
