//! Engine-independent port of the social half of `TalkingScript`.
//!
//! In the original, `TalkingScript.Update` is a large state machine driven by
//! `StudentScript.Interaction`.  This module ports the gossip branch
//! (`Interaction == 3`), which mutates `StudentManager.StudentReps`, the
//! speaker's `PendingRep` and the player's `Reputation.PendingRep`.
//!
//! Unity animation, audio and subtitle playback are represented as data in the
//! returned tick; the rules, thresholds and reputation maths are kept intact.
//!
//! Evidence: `TalkingScript.Update` and
//! `TalkingScript.CheckForGossipSpecialCase` (Assembly-CSharp.dll, token
//! `0x020004f8`, MVID `21726296-7719-4c5f-b084-bbb044d2415a`).

use serde::{Deserialize, Serialize};

use crate::enums::ClubType;
use crate::globals::conversation_globals;
use crate::social::SocialClass;

/// `StudentManagerScript.StudentReps` is indexed 1..100; slot 0 is unused.
pub const STUDENT_REPS_LEN: usize = 101;

/// `Topics[StudentID].Topics[19]`: the student's opinion about gossip.
pub const GOSSIP_TOPIC: i32 = 19;

pub const REJECT_RESPECT: &str =
    "Hey! I have a lot of respect for that person! Don't say anything weird about them!";
pub const REJECT_SISTER: &str = "Hey! She's my sister! Don't say anything weird about her!";
pub const REJECT_FRIEND: &str = "Hey! That's my friend! Don't say anything weird about them!";
pub const REJECT_FRIEND_SHE: &str =
    "Hey! She's my friend! Don't say anything weird about her!";
pub const REJECT_FRIEND_HE: &str = "Hey! He's my friend! Don't say anything weird about him!";
pub const REJECT_BESTIE: &str = "Hey! She's my bestie! Don't say anything weird about her!";
pub const REJECT_CLUBMATE_HE: &str =
    "Hey! He's my clubmate! Don't say anything weird about him!";
pub const REJECT_CLUBMATE_SHE: &str =
    "Hey! She's my clubmate! Don't say anything weird about her!";
pub const REJECT_BOYFRIEND: &str = "Hey! He's my boyfriend! Don't say anything weird about him!";
pub const REJECT_GIRLFRIEND: &str =
    "Hey! She's my girlfriend! Don't say anything weird about her!";
pub const REJECT_SUITOR: &str =
    "Hey! I don't appreciate you saying things like that about her!";
pub const GOSSIP_AGREE: &str = "Ugh, I can't get along with people like that...";

/// `TalkingScript.RejectGossip` + `RejectGossipLine`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct GossipSpecialCase {
    pub reject: bool,
    pub line: Option<&'static str>,
}

/// The `StudentScript` fields read by the gossip branch.
///
/// The real type is a Unity `MonoBehaviour` with ~300 fields; this snapshot
/// only carries the values used by the conversation rules.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TalkingStudent {
    pub student_id: i32,
    pub name: String,
    pub club: ClubType,
    /// `StudentScript.OriginalClub` (used by the martial-arts special case).
    pub original_club: ClubType,
    pub male: bool,
    pub crush: i32,
    pub partner_id: i32,
    pub in_couple: bool,
    pub friend: bool,
    pub reputation: f32,
    pub pending_rep: f32,
    pub gossip_bonus: i32,
    pub gossiped: bool,
}

impl Default for TalkingStudent {
    fn default() -> Self {
        Self {
            student_id: 0,
            name: String::new(),
            club: ClubType::None,
            original_club: ClubType::None,
            male: false,
            crush: 0,
            partner_id: 0,
            in_couple: false,
            friend: false,
            reputation: 0.0,
            pending_rep: 0.0,
            gossip_bonus: 0,
            gossiped: false,
        }
    }
}

impl TalkingStudent {
    pub fn new(student_id: i32) -> Self {
        Self {
            student_id,
            ..Default::default()
        }
    }
}

/// The `StudentManagerScript` / `ReputationScript` state used by gossip.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TalkingWorld {
    pub eighties: bool,
    pub rival_id: i32,
    /// `StudentManagerScript.SuitorIDs`; index 0 is unused, like the original.
    pub suitor_ids: Vec<i32>,
    pub embarrassing_secret: bool,
    /// `StudentManagerScript.StudentReps`, one float per student.
    pub student_reps: Vec<f32>,
    /// `ReputationScript.Reputation` (current, not pending).
    pub reputation: f32,
    pub class: SocialClass,
    pub panties_equipped: i32,
}

impl Default for TalkingWorld {
    fn default() -> Self {
        Self {
            eighties: false,
            rival_id: 0,
            suitor_ids: vec![0; 11],
            embarrassing_secret: false,
            student_reps: vec![0.0; STUDENT_REPS_LEN],
            reputation: 0.0,
            class: SocialClass::default(),
            panties_equipped: 0,
        }
    }
}

impl TalkingWorld {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn student_rep(&self, student_id: i32) -> f32 {
        self.student_reps
            .get(student_id as usize)
            .copied()
            .unwrap_or(0.0)
    }
}

/// The `DialogueWheel.Victim` side of the conversation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GossipTarget<'a> {
    pub student_id: i32,
    pub name: &'a str,
    pub club: ClubType,
    pub male: bool,
}

/// `TalkingScript.CheckForGossipSpecialCase`.
///
/// The original checks, in order:
/// 1. (non-Eighties) the crush, the hard-coded ID pairs and the 56..60 range,
///    plus a Martial Arts member gossiping about student 10;
/// 2. (Eighties) the 2..5 and 6..10 friend groups;
/// 3. a shared club (with a special "bestie" line for bullies);
/// 4. the speaker's partner;
/// 5. the suitor list (starting at index 1).
///
/// Later checks overwrite the rejection line, exactly like the original.
pub fn check_for_gossip_special_case(
    speaker: &TalkingStudent,
    victim: GossipTarget<'_>,
    world: &TalkingWorld,
) -> GossipSpecialCase {
    let victim_id = victim.student_id;
    let mut result = GossipSpecialCase::default();

    if !world.eighties {
        let id = speaker.student_id;
        let special_pair = victim_id == speaker.crush
            || (speaker.original_club == ClubType::MartialArts && victim_id == 10)
            || matches!(
                (id, victim_id),
                (2, 3) | (3, 2) | (10, 11) | (11, 10) | (25, 30) | (30, 25) | (70, 46)
            )
            || (id > 55 && id < 61 && victim_id > 55 && victim_id < 61);

        if special_pair {
            let line = if (speaker.original_club == ClubType::MartialArts && victim_id == 10)
                || (speaker.student_id == 70 && victim_id == 46)
                || victim_id == speaker.crush
            {
                REJECT_RESPECT
            } else if victim_id < 4 {
                REJECT_SISTER
            } else {
                REJECT_FRIEND
            };
            result.reject = true;
            result.line = Some(line);
        }
    } else if speaker.student_id > 1 && speaker.student_id < 6 && victim_id < 6 {
        result.reject = true;
        result.line = Some(REJECT_FRIEND_SHE);
    } else if speaker.student_id > 5 && speaker.student_id < 11 && victim_id > 5 && victim_id < 11
    {
        result.reject = true;
        result.line = Some(REJECT_FRIEND_HE);
    }

    if speaker.club != ClubType::None && speaker.club == victim.club {
        result.reject = true;
        result.line = Some(if speaker.club == ClubType::Bully {
            REJECT_BESTIE
        } else if victim.male {
            REJECT_CLUBMATE_HE
        } else {
            REJECT_CLUBMATE_SHE
        });
    }

    if speaker.in_couple && victim_id == speaker.partner_id {
        result.reject = true;
        result.line = Some(if victim.male {
            REJECT_BOYFRIEND
        } else {
            REJECT_GIRLFRIEND
        });
    }

    for i in 1..11 {
        if world.suitor_ids.get(i).copied().unwrap_or(0) == speaker.student_id
            && victim_id == speaker.crush
        {
            result.reject = true;
            result.line = Some(REJECT_SUITOR);
        }
    }

    result
}

/// Input of one gossip interaction (`StudentScript.Interaction == 3`).
#[derive(Clone, Copy, Debug)]
pub struct GossipInput<'a> {
    pub speaker: &'a TalkingStudent,
    pub victim: GossipTarget<'a>,
    /// `Topics[speaker.StudentID].Topics[19]` (0 = neutral, 1 = dislikes, 2 = enjoys).
    pub topic_opinion: i32,
    /// `DialogueWheel.TopicInterface.Success`.
    pub topic_success: bool,
    /// `DialogueWheel.TopicInterface.TopicSelected`.
    pub topic_selected: i32,
}

/// Notification calls made by the gossip branch.
#[derive(Clone, Debug, PartialEq)]
pub enum GossipNotice {
    /// Type 18 notification with the victim's new `StudentReps` value.
    Reputation {
        victim_name: String,
        new_rep: f32,
    },
    /// Type 9 notification (`"Socializing"` / topic name).
    Topic { topic: i32 },
}

/// State changes produced by one gossip interaction.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GossipTick {
    /// The delinquent club skips the whole branch.
    pub skipped: bool,
    /// `TalkingScript.RejectGossip`.
    pub rejected: bool,
    /// `TalkingScript.RejectGossipLine`.
    pub reject_line: Option<&'static str>,
    /// Hard-coded agreeing line shown for an accepted rumor.
    pub dialogue: Option<&'static str>,
    /// The original asks the persona subtitle to speak instead.
    pub persona_response: bool,
    /// `StudentScript.Gossiped`.
    pub gossiped: bool,
    /// `StudentScript.GossipBonus`.
    pub gossip_bonus: i32,
    /// Applied to `StudentManager.StudentReps[victim]`.
    pub victim_rep_delta: f32,
    /// Applied to `ReputationScript.PendingRep`.
    pub reputation_pending_delta: f32,
    /// Applied to `StudentScript.PendingRep`.
    pub speaker_pending_rep_delta: f32,
    /// Topics added through `ConversationGlobals.SetTopicLearnedByStudent`.
    pub learned_topics: Vec<i32>,
    pub notifications: Vec<GossipNotice>,
}

/// `TalkingScript.Update`, gossip branch (`Interaction == 3`, `TalkTimer == 3`).
///
/// The caller must have selected the victim in `DialogueWheel`; the original
/// uses `TopicInterface.Success` to distinguish an accepted rumor from a
/// refusal, and `Topics[speaker][19]` to pick the reputation penalty.
pub fn gossip(input: GossipInput<'_>, world: &mut TalkingWorld) -> GossipTick {
    let mut tick = GossipTick::default();

    // `if (S.Club == 14) { ... }` — delinquents never gossip.
    if input.speaker.club == ClubType::Delinquent {
        tick.skipped = true;
        return tick;
    }

    // Set before the special-case check in the original.
    tick.gossiped = true;

    let special = check_for_gossip_special_case(input.speaker, input.victim, world);
    if special.reject {
        tick.rejected = true;
        tick.reject_line = special.line;
        tick.reputation_pending_delta = -1.0;
        tick.speaker_pending_rep_delta = -1.0;
        return tick;
    }

    if !input.topic_success {
        // Refused: the persona speaks, and the penalty depends on the
        // listener's opinion about gossip.
        tick.persona_response = true;
        let penalty = match input.topic_opinion {
            2 => 1.0,
            1 => 3.0,
            _ => 2.0,
        };
        tick.reputation_pending_delta = -penalty;
        tick.speaker_pending_rep_delta = -penalty;
    } else {
        tick.dialogue = Some(GOSSIP_AGREE);

        let mut bonus = 0;
        if world.panties_equipped == 9 {
            bonus += 1;
        }
        if world.class.social_bonus > 0 {
            bonus += 1;
        }
        if input.speaker.friend {
            bonus += 1;
        }
        if world.embarrassing_secret && input.victim.student_id == world.rival_id {
            bonus += 1;
        }
        if (input.speaker.male && world.class.seduction + world.class.seduction_bonus > 0)
            || world.class.seduction == 5
        {
            bonus += 1;
        }
        if world.reputation > 33.333_328 {
            bonus += 1;
        }
        if input.speaker.club == ClubType::Bully {
            bonus += 1;
        }
        bonus += world.class.psychology_grade + world.class.psychology_bonus;
        tick.gossip_bonus = bonus;

        // `StudentReps[Victim] -= 1 + GossipBonus`
        let victim_delta = -(1.0 + bonus as f32);
        tick.victim_rep_delta = victim_delta;
        if let Some(rep) = world.student_reps.get_mut(input.victim.student_id as usize) {
            *rep += victim_delta;
        }

        if input.speaker.club != ClubType::Bully {
            let penalty = if input.topic_opinion == 1 { 2.0 } else { 1.0 };
            tick.reputation_pending_delta = -penalty;
            tick.speaker_pending_rep_delta = -penalty;
        }

        let new_rep = world.student_rep(input.victim.student_id);
        tick.notifications.push(GossipNotice::Reputation {
            victim_name: input.victim.name.to_string(),
            new_rep,
        });
    }

    // The shared tail of every accepted/refused branch learns the selected
    // topic and topic 19 for the speaker.
    learn_topic(input.speaker.student_id, input.topic_selected, &mut tick);
    learn_topic(input.speaker.student_id, GOSSIP_TOPIC, &mut tick);

    tick
}

fn learn_topic(student_id: i32, topic: i32, tick: &mut GossipTick) {
    if !conversation_globals::get_topic_learned_by_student(topic, student_id) {
        conversation_globals::set_topic_learned_by_student(topic, student_id, true);
        tick.learned_topics.push(topic);
        tick.notifications.push(GossipNotice::Topic { topic });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game_globals;
    use crate::prefs;

    fn fresh() -> TalkingWorld {
        prefs::reset();
        game_globals::set_profile(1);
        game_globals::set_eighties(false);
        conversation_globals::delete_all();
        TalkingWorld::new()
    }

    fn speaker(id: i32) -> TalkingStudent {
        TalkingStudent::new(id)
    }

    fn target(id: i32) -> GossipTarget<'static> {
        GossipTarget {
            student_id: id,
            name: "Victim",
            club: ClubType::None,
            male: false,
        }
    }

    fn gossip_input<'a>(
        speaker: &'a TalkingStudent,
        victim: GossipTarget<'a>,
        opinion: i32,
    ) -> GossipInput<'a> {
        GossipInput {
            speaker,
            victim,
            topic_opinion: opinion,
            topic_success: true,
            topic_selected: 1,
        }
    }

    #[test]
    fn crush_is_a_special_case_with_the_respect_line() {
        let world = fresh();
        let mut s = speaker(5);
        s.crush = 10;
        let result = check_for_gossip_special_case(&s, target(10), &world);
        assert!(result.reject);
        assert_eq!(result.line, Some(REJECT_RESPECT));
    }

    #[test]
    fn martial_arts_member_cannot_gossip_about_student_10() {
        let world = fresh();
        let mut s = speaker(5);
        s.original_club = ClubType::MartialArts;
        let result = check_for_gossip_special_case(&s, target(10), &world);
        assert!(result.reject);
        assert_eq!(result.line, Some(REJECT_RESPECT));
    }

    #[test]
    fn hard_coded_pairs_reject_even_without_a_crush() {
        let world = fresh();
        for (speaker_id, victim_id) in [
            (2, 3),
            (3, 2),
            (10, 11),
            (11, 10),
            (25, 30),
            (30, 25),
            (70, 46),
        ] {
            let result =
                check_for_gossip_special_case(&speaker(speaker_id), target(victim_id), &world);
            assert!(result.reject, "{speaker_id}->{victim_id} should reject");
            if speaker_id == 70 && victim_id == 46 {
                assert_eq!(result.line, Some(REJECT_RESPECT));
            } else if victim_id < 4 {
                assert_eq!(result.line, Some(REJECT_SISTER));
            } else {
                assert_eq!(result.line, Some(REJECT_FRIEND));
            }
        }
    }

    #[test]
    fn the_55_to_61_range_is_rejected_as_friends() {
        let world = fresh();
        let result = check_for_gossip_special_case(&speaker(56), target(60), &world);
        assert!(result.reject);
        assert_eq!(result.line, Some(REJECT_FRIEND));
    }

    #[test]
    fn clubmates_and_bullies_are_rejected() {
        let world = fresh();
        let mut s = speaker(20);
        s.club = ClubType::Science;
        let mut t = target(21);
        t.club = ClubType::Science;
        let result = check_for_gossip_special_case(&s, t, &world);
        assert!(result.reject);
        assert_eq!(result.line, Some(REJECT_CLUBMATE_SHE));

        s.club = ClubType::Bully;
        t.club = ClubType::Bully;
        t.male = true;
        let result = check_for_gossip_special_case(&s, t, &world);
        assert_eq!(result.line, Some(REJECT_BESTIE));

        t.male = true;
        s.club = ClubType::Sports;
        t.club = ClubType::Sports;
        let result = check_for_gossip_special_case(&s, t, &world);
        assert_eq!(result.line, Some(REJECT_CLUBMATE_HE));
    }

    #[test]
    fn partner_and_suitor_checks_overwrite_the_line() {
        let world = fresh();
        let mut s = speaker(20);
        s.club = ClubType::Science;
        s.in_couple = true;
        s.partner_id = 21;
        let mut t = target(21);
        t.club = ClubType::Science;
        t.male = true;
        let result = check_for_gossip_special_case(&s, t, &world);
        assert!(result.reject);
        assert_eq!(result.line, Some(REJECT_BOYFRIEND));

        let mut world = fresh();
        world.suitor_ids[3] = 20;
        let mut s = speaker(20);
        s.crush = 30;
        let result = check_for_gossip_special_case(&s, target(30), &world);
        assert!(result.reject);
        assert_eq!(result.line, Some(REJECT_SUITOR));
    }

    #[test]
    fn eighties_uses_the_friend_groups() {
        let mut world = fresh();
        world.eighties = true;
        let result = check_for_gossip_special_case(&speaker(2), target(5), &world);
        assert!(result.reject);
        assert_eq!(result.line, Some(REJECT_FRIEND_SHE));

        let result = check_for_gossip_special_case(&speaker(6), target(10), &world);
        assert!(result.reject);
        assert_eq!(result.line, Some(REJECT_FRIEND_HE));

        let result = check_for_gossip_special_case(&speaker(60), target(30), &world);
        assert!(!result.reject);
    }

    #[test]
    fn accepted_gossip_subtracts_student_reps_and_pending_reputation() {
        let mut world = fresh();
        world.student_reps[10] = 50.0;
        let s = speaker(5);
        let tick = gossip(gossip_input(&s, target(10), 0), &mut world);

        assert!(!tick.rejected);
        assert_eq!(tick.gossip_bonus, 0);
        assert_eq!(tick.victim_rep_delta, -1.0);
        assert_eq!(world.student_reps[10], 49.0);
        assert_eq!(tick.reputation_pending_delta, -1.0);
        assert_eq!(tick.speaker_pending_rep_delta, -1.0);
        assert_eq!(tick.dialogue, Some(GOSSIP_AGREE));
        assert!(tick.gossiped);
        assert_eq!(
            tick.notifications[0],
            GossipNotice::Reputation {
                victim_name: "Victim".to_string(),
                new_rep: 49.0
            }
        );
    }

    #[test]
    fn gossip_bonus_uses_every_original_bonus() {
        let mut world = fresh();
        world.panties_equipped = 9;
        world.class.social_bonus = 1;
        world.class.seduction = 5;
        world.class.psychology_grade = 2;
        world.class.psychology_bonus = 1;
        world.embarrassing_secret = true;
        world.rival_id = 10;
        world.reputation = 34.0;
        world.student_reps[10] = 20.0;
        let mut s = speaker(5);
        s.friend = true;
        s.male = true;
        s.club = ClubType::Bully;

        let tick = gossip(gossip_input(&s, target(10), 2), &mut world);

        // 1 panties + 1 social + 1 friend + 1 secret/rival + 1 seduction
        // + 1 reputation + 1 bully + 3 psychology = 10
        assert_eq!(tick.gossip_bonus, 10);
        assert_eq!(tick.victim_rep_delta, -11.0);
        assert_eq!(world.student_reps[10], 9.0);
        // Bullies skip the opinion penalty on accepted gossip.
        assert_eq!(tick.reputation_pending_delta, 0.0);
        assert_eq!(tick.speaker_pending_rep_delta, 0.0);
    }

    #[test]
    fn disliking_gossip_costs_two_reputation() {
        let mut world = fresh();
        let s = speaker(5);
        let tick = gossip(gossip_input(&s, target(10), 1), &mut world);
        assert_eq!(tick.reputation_pending_delta, -2.0);
        assert_eq!(tick.speaker_pending_rep_delta, -2.0);
    }

    #[test]
    fn rejected_gossip_costs_one_and_skips_topic_learning() {
        let mut world = fresh();
        let mut s = speaker(5);
        s.crush = 10;
        let tick = gossip(gossip_input(&s, target(10), 0), &mut world);
        assert!(tick.rejected);
        assert_eq!(tick.reject_line, Some(REJECT_RESPECT));
        assert_eq!(tick.reputation_pending_delta, -1.0);
        assert!(tick.learned_topics.is_empty());
        assert!(tick.notifications.is_empty());
    }

    #[test]
    fn refused_topic_penalties_follow_the_opinion() {
        let mut world = fresh();
        for (opinion, penalty) in [(2, -1.0), (1, -3.0), (0, -2.0)] {
            let s = speaker(5);
            let mut input = gossip_input(&s, target(10), opinion);
            input.topic_success = false;
            let tick = gossip(input, &mut world);
            assert!(tick.persona_response);
            assert_eq!(tick.reputation_pending_delta, penalty, "opinion {opinion}");
            assert_eq!(tick.victim_rep_delta, 0.0);
        }
    }

    #[test]
    fn gossip_learns_the_selected_topic_and_topic_19() {
        let mut world = fresh();
        let s = speaker(5);
        let tick = gossip(gossip_input(&s, target(10), 0), &mut world);

        assert_eq!(tick.learned_topics, vec![1, GOSSIP_TOPIC]);
        assert!(conversation_globals::get_topic_learned_by_student(1, 5));
        assert!(conversation_globals::get_topic_learned_by_student(
            GOSSIP_TOPIC,
            5
        ));

        let tick = gossip(gossip_input(&s, target(10), 0), &mut world);
        assert!(tick.learned_topics.is_empty());
    }

    #[test]
    fn delinquents_skip_gossip_entirely() {
        let mut world = fresh();
        let mut s = speaker(5);
        s.club = ClubType::Delinquent;
        let tick = gossip(gossip_input(&s, target(10), 0), &mut world);
        assert!(tick.skipped);
        assert!(!tick.gossiped);
        assert!(tick.learned_topics.is_empty());
    }
}
