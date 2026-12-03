//! Engine-independent port of `DatingMinigameScript.cs`: matchmaking affection,
//! multiplier calculation, topics, compliments, trait show-offs, and gifts.

use serde::{Deserialize, Serialize};

use crate::globals::{collectible_globals, dating_globals};

/// Suitor traits evaluated during matchmaking (`DatingMinigameScript.TraitSelected`).
#[repr(i32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum SuitorTrait {
    Courage = 1,
    Wisdom = 2,
    Strength = 3,
}

impl SuitorTrait {
    pub const ALL: [Self; 3] = [Self::Courage, Self::Wisdom, Self::Strength];

    pub const fn from_index(index: i32) -> Option<Self> {
        match index {
            1 => Some(Self::Courage),
            2 => Some(Self::Wisdom),
            3 => Some(Self::Strength),
            _ => None,
        }
    }

    pub const fn array_index(self) -> usize {
        (self as i32 - 1) as usize
    }
}

/// Rival opinion values stored in `Topics.json` (`DatingMinigameScript.Opinion`).
#[repr(i32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum TopicOpinion {
    Neutral = 0,
    Dislike = 1,
    Like = 2,
}

impl TopicOpinion {
    pub const fn from_i32(value: i32) -> Option<Self> {
        match value {
            0 => Some(Self::Neutral),
            1 => Some(Self::Dislike),
            2 => Some(Self::Like),
            _ => None,
        }
    }
}

/// Compliment IDs (`1..=10`) that increase affection (`DatingMinigameScript` line 706).
const POSITIVE_COMPLIMENTS: [usize; 5] = [1, 4, 5, 8, 9];

/// Computes `AffectionLevel` (`0..=5`) from `affection` (`DatingMinigameScript.CalculateAffection`).
pub fn affection_level(affection: f32) -> i32 {
    let clamped = if affection > 100.0 { 100.0 } else { affection };
    if clamped == 0.0 {
        0
    } else if clamped < 25.0 {
        1
    } else if clamped < 50.0 {
        2
    } else if clamped < 75.0 {
        3
    } else if clamped < 100.0 {
        4
    } else {
        5
    }
}

/// Inputs to `DatingMinigameScript.CalculateMultiplier`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MultiplierInput {
    pub hairstyle_matches: bool,
    pub accessory_matches: bool,
    pub eyewear_matches: bool,
    pub skin_color_matches: bool,
    pub hair_color_matches: bool,
    pub jewelry_matches: bool,
    pub panties_equipped: i32,
    pub seduction_total: i32,
    pub psychology_total: i32,
}

/// Computes the matchmaking affection multiplier (`DatingMinigameScript.CalculateMultiplier`).
pub fn calculate_multiplier(input: &MultiplierInput) -> i32 {
    let mut multiplier = 1;
    for matched in [
        input.hairstyle_matches,
        input.accessory_matches,
        input.eyewear_matches,
        input.skin_color_matches,
        input.hair_color_matches,
        input.jewelry_matches,
    ] {
        if matched {
            multiplier += 1;
        }
    }
    if input.panties_equipped == 2 {
        multiplier += 1;
    }
    if input.seduction_total > 0 {
        multiplier += input.seduction_total;
    }
    if input.psychology_total > 0 {
        multiplier += input.psychology_total;
    }
    multiplier
}

/// Reaction to discussing a topic or giving a compliment.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reaction {
    Positive,
    Negative,
    Neutral,
}

/// Outcome of showing off a suitor trait.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShowOffOutcome {
    Impressed { new_demonstrated: i32 },
    TraitZero,
    AlreadyShown,
    NotDesiredTrait,
}

/// State of a matchmaking session (`DatingMinigameScript`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct DatingSession {
    pub affection: f32,
    pub affection_level: i32,
    pub multiplier: i32,
    pub desired_trait: SuitorTrait,
    /// Indices `1..=25` track discussed topics.
    pub topics_discussed: [bool; 26],
    /// Indices `1..=10` track given compliments.
    pub compliments_given: [bool; 11],
    /// Suitor trait levels (`Courage`, `Wisdom`, `Strength`).
    pub traits: [i32; 3],
    /// Already demonstrated counts (`Courage`, `Wisdom`, `Strength`).
    pub traits_demonstrated: [i32; 3],
    /// Indices `1..=4` map to `CollectibleGlobals.GiftPurchased(6..=9)`.
    pub gifts_purchased: [bool; 5],
    /// Indices `1..=4` map to `CollectibleGlobals.GiftGiven(1..=4)`.
    pub gifts_given: [bool; 5],
    pub data_needs_saving: bool,
    pub gift_status_needs_saving: bool,
}

impl DatingSession {
    pub fn new(desired_trait: SuitorTrait, multiplier: i32) -> Self {
        Self {
            affection: 0.0,
            affection_level: 0,
            multiplier,
            desired_trait,
            topics_discussed: [false; 26],
            compliments_given: [false; 11],
            traits: [0; 3],
            traits_demonstrated: [0; 3],
            gifts_purchased: [false; 5],
            gifts_given: [false; 5],
            data_needs_saving: false,
            gift_status_needs_saving: false,
        }
    }

    /// Loads saved matchmaking state (`DatingMinigameScript.Start` & prompt activation).
    pub fn load_from_globals(desired_trait: SuitorTrait, multiplier: i32) -> Self {
        let mut session = Self::new(desired_trait, multiplier);
        session.set_affection(dating_globals::affection());
        for i in 1..26 {
            session.topics_discussed[i] = dating_globals::get_topic_discussed(i as i32);
        }
        for i in 1..11 {
            session.compliments_given[i] = dating_globals::get_compliment_given(i as i32);
        }
        for tr in SuitorTrait::ALL {
            let idx = tr.array_index();
            session.traits[idx] = dating_globals::get_suitor_trait(tr as i32);
            session.traits_demonstrated[idx] = dating_globals::get_trait_demonstrated(tr as i32);
        }
        for i in 1..5 {
            session.gifts_purchased[i] = collectible_globals::get_gift_purchased(i as i32 + 5);
            session.gifts_given[i] = collectible_globals::get_gift_given(i as i32);
        }
        session
    }

    /// Persists topics, compliments, traits, and affection (`SaveTopicsAndCompliments`).
    pub fn save_topics_and_compliments(&self) {
        for i in 1..26 {
            dating_globals::set_topic_discussed(i as i32, self.topics_discussed[i]);
        }
        for i in 1..11 {
            dating_globals::set_compliment_given(i as i32, self.compliments_given[i]);
        }
        for tr in SuitorTrait::ALL {
            let idx = tr.array_index();
            dating_globals::set_trait_demonstrated(tr as i32, self.traits_demonstrated[idx]);
            dating_globals::set_suitor_trait(tr as i32, self.traits[idx]);
        }
        dating_globals::set_affection(self.affection);
    }

    /// Persists gift ownership and given flags (`SaveGiftStatus`).
    pub fn save_gift_status(&self) {
        for i in 1..5 {
            collectible_globals::set_gift_purchased(i as i32 + 5, self.gifts_purchased[i]);
            collectible_globals::set_gift_given(i as i32, self.gifts_given[i]);
        }
    }

    pub fn should_confess_to_suitor(&self) -> bool {
        self.affection_level == 5
    }

    /// Discusses a topic (`1..=25`) positively or negatively (`DatingMinigameScript` lines 601-670).
    pub fn discuss_topic(
        &mut self,
        topic_id: usize,
        opinion: TopicOpinion,
        negative: bool,
    ) -> Option<Reaction> {
        if !(1..26).contains(&topic_id) {
            return None;
        }
        self.topics_discussed[topic_id] = true;
        let reaction = match (negative, opinion) {
            (true, TopicOpinion::Like) | (false, TopicOpinion::Dislike) => {
                self.apply_affection_delta(-1.0);
                Reaction::Negative
            }
            (true, TopicOpinion::Dislike) | (false, TopicOpinion::Like) => {
                self.apply_affection_delta(self.multiplier as f32);
                Reaction::Positive
            }
            (_, TopicOpinion::Neutral) => Reaction::Neutral,
        };
        Some(reaction)
    }

    /// Gives a compliment (`1..=10`) (`DatingMinigameScript` lines 700-727).
    pub fn give_compliment(&mut self, compliment_id: usize) -> Option<Reaction> {
        if !(1..11).contains(&compliment_id) {
            return None;
        }
        self.compliments_given[compliment_id] = true;
        if POSITIVE_COMPLIMENTS.contains(&compliment_id) {
            self.apply_affection_delta(self.multiplier as f32);
            Some(Reaction::Positive)
        } else {
            self.apply_affection_delta(-1.0);
            Some(Reaction::Negative)
        }
    }

    /// Shows off `trait_kind` (`DatingMinigameScript` lines 752-808).
    pub fn show_off_trait(&mut self, trait_kind: SuitorTrait) -> ShowOffOutcome {
        if trait_kind != self.desired_trait {
            return ShowOffOutcome::NotDesiredTrait;
        }
        let idx = trait_kind.array_index();
        let level = self.traits[idx];
        if level > self.traits_demonstrated[idx] {
            self.traits_demonstrated[idx] += 1;
            self.apply_affection_delta(self.multiplier as f32);
            ShowOffOutcome::Impressed {
                new_demonstrated: self.traits_demonstrated[idx],
            }
        } else if level == 0 {
            ShowOffOutcome::TraitZero
        } else {
            ShowOffOutcome::AlreadyShown
        }
    }

    /// Gives a purchased gift (`1..=4`) (`DatingMinigameScript` lines 838-869).
    pub fn give_gift(&mut self, gift_id: usize) -> bool {
        if !(1..5).contains(&gift_id) || !self.gifts_purchased[gift_id] {
            return false;
        }
        self.gift_status_needs_saving = true;
        self.gifts_purchased[gift_id] = false;
        self.gifts_given[gift_id] = true;
        self.apply_affection_delta(self.multiplier as f32);
        true
    }

    fn set_affection(&mut self, value: f32) {
        self.affection = value.clamp(0.0, 100.0);
        self.affection_level = affection_level(self.affection);
    }

    fn apply_affection_delta(&mut self, delta: f32) {
        let updated = (self.affection + delta).clamp(0.0, 100.0);
        self.affection = updated;
        self.affection_level = affection_level(updated);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{game_globals, prefs};

    #[test]
    fn affection_level_boundaries() {
        assert_eq!(affection_level(0.0), 0);
        assert_eq!(affection_level(0.1), 1);
        assert_eq!(affection_level(24.99), 1);
        assert_eq!(affection_level(25.0), 2);
        assert_eq!(affection_level(50.0), 3);
        assert_eq!(affection_level(75.0), 4);
        assert_eq!(affection_level(99.99), 4);
        assert_eq!(affection_level(100.0), 5);
        assert_eq!(affection_level(140.0), 5);
    }

    #[test]
    fn multiplier_counts_appearance_panties_and_stats() {
        let mult = calculate_multiplier(&MultiplierInput {
            hairstyle_matches: true,
            eyewear_matches: true,
            jewelry_matches: true,
            panties_equipped: 2,
            seduction_total: 3,
            psychology_total: 2,
            ..Default::default()
        });
        assert_eq!(mult, 1 + 3 + 1 + 3 + 2);
    }

    #[test]
    fn dating_actions_update_affection_and_flags() {
        let mut session = DatingSession::new(SuitorTrait::Wisdom, 10);
        session.traits[SuitorTrait::Wisdom.array_index()] = 1;
        session.gifts_purchased[2] = true;

        assert_eq!(
            session.discuss_topic(3, TopicOpinion::Like, false),
            Some(Reaction::Positive)
        );
        assert_eq!(session.affection, 10.0);
        assert!(session.topics_discussed[3]);

        assert_eq!(
            session.discuss_topic(4, TopicOpinion::Like, true),
            Some(Reaction::Negative)
        );
        assert_eq!(session.affection, 9.0);

        assert_eq!(session.give_compliment(4), Some(Reaction::Positive));
        assert_eq!(session.give_compliment(2), Some(Reaction::Negative));
        assert_eq!(session.affection, 18.0);

        assert_eq!(
            session.show_off_trait(SuitorTrait::Courage),
            ShowOffOutcome::NotDesiredTrait
        );
        assert_eq!(
            session.show_off_trait(SuitorTrait::Wisdom),
            ShowOffOutcome::Impressed {
                new_demonstrated: 1
            }
        );
        assert_eq!(
            session.show_off_trait(SuitorTrait::Wisdom),
            ShowOffOutcome::AlreadyShown
        );

        assert!(session.give_gift(2));
        assert!(!session.give_gift(2));
        assert!(session.gifts_given[2]);
        assert!(session.gift_status_needs_saving);
        assert_eq!(session.affection, 38.0);
        assert_eq!(session.affection_level, 2);
    }

    #[test]
    fn globals_round_trip() {
        prefs::reset();
        game_globals::set_profile(1);
        let mut session = DatingSession::new(SuitorTrait::Strength, 25);
        session.traits = [1, 2, 4];
        session.gifts_purchased[1] = true;
        session.discuss_topic(12, TopicOpinion::Dislike, true);
        session.give_compliment(9);
        session.show_off_trait(SuitorTrait::Strength);
        session.give_gift(1);
        session.save_topics_and_compliments();
        session.save_gift_status();

        let loaded = DatingSession::load_from_globals(SuitorTrait::Strength, 25);
        assert_eq!(loaded.affection, 100.0);
        assert!(loaded.should_confess_to_suitor());
        assert!(loaded.topics_discussed[12]);
        assert!(loaded.compliments_given[9]);
        assert_eq!(loaded.traits, [1, 2, 4]);
        assert_eq!(loaded.traits_demonstrated, [0, 0, 1]);
        assert!(!loaded.gifts_purchased[1]);
        assert!(loaded.gifts_given[1]);
    }
}
