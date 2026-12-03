//! Engine-independent port of `SocialScript.cs`.
//!
//! `SocialScript` is the dialogue-wheel submenu where the player talks to a
//! student: negative/positive gossip, compliments, showing off a school
//! subject, giving money and the friendship bar.  The original mixes UI
//! widgets with the social rules; this port keeps the rules and exposes the
//! labels, button states and inventory changes as [`SocialTick`] values.

use serde::{Deserialize, Serialize};

use crate::enums::{ClubType, PersonaType};
use crate::globals::{conversation_globals, game_globals, student_globals};

/// `StudentFriendships` / flags are indexed `1..100`; index 0 is unused.
pub const SOCIAL_ARRAY_LEN: usize = 101;

/// Default `StudentThresholds` value for students without a special one.
pub const DEFAULT_FRIENDSHIP_THRESHOLD: f32 = 0.5;

/// The `StudentScript` fields read by `SocialScript`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SocialStudent {
    pub student_id: usize,
    pub club: ClubType,
    pub persona: PersonaType,
    pub traumatized: bool,
    pub male: bool,
    pub friend: bool,
    pub new_friend: bool,
    pub chameleon: bool,
}

impl Default for SocialStudent {
    fn default() -> Self {
        Self {
            student_id: 0,
            club: ClubType::None,
            persona: PersonaType::None,
            traumatized: false,
            male: false,
            friend: false,
            new_friend: false,
            chameleon: false,
        }
    }
}

/// The `Yandere.Class` values used by `SocialScript` and `CalculateRepBonus`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct SocialClass {
    pub biology_grade: i32,
    pub biology_bonus: i32,
    pub chemistry_grade: i32,
    pub chemistry_bonus: i32,
    pub language_grade: i32,
    pub language_bonus: i32,
    pub physical_grade: i32,
    pub physical_bonus: i32,
    pub psychology_grade: i32,
    pub psychology_bonus: i32,
    pub social_bonus: i32,
    pub seduction: i32,
    pub seduction_bonus: i32,
}

/// The `Yandere` / `StudentManager` state used by `SocialScript`.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct SocialWorld {
    pub eighties: bool,
    pub money: f32,
    pub panties_equipped: i32,
    /// `JSON.Topics[StudentID].Topics[25]`: 1 = dislikes money, 2 = likes it.
    pub money_opinion: i32,
}

impl Default for SocialWorld {
    fn default() -> Self {
        Self {
            eighties: false,
            money: 100.0,
            panties_equipped: 0,
            money_opinion: 0,
        }
    }
}

/// `SocialScript.UpdateButtons` output.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SocialButtons {
    /// `Bar.localScale.x`.
    pub bar_scale: f32,
    pub divider_x: f32,
    pub acquaintance_x: f32,
    pub friend_x: f32,
    /// `Button[1..5].alpha`; index 0 is unused.
    pub alphas: [f32; 6],
    /// `Checkmark[1..4]`; index 0 is unused.
    pub checkmarks: [bool; 5],
    pub multiplier: i32,
    /// `PsychologyBonusLabel.text`.
    pub psychology_label: String,
}

impl Default for SocialButtons {
    fn default() -> Self {
        Self {
            bar_scale: 0.0,
            divider_x: 0.0,
            acquaintance_x: 0.0,
            friend_x: 0.0,
            alphas: [1.0; 6],
            checkmarks: [false; 5],
            multiplier: 1,
            psychology_label: String::new(),
        }
    }
}

/// Mutations produced by a social action.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SocialTick {
    /// `DialogueLabel.text`, when the original hard-codes it.
    pub dialogue: Option<&'static str>,
    /// The caller should use the persona subtitle instead of a fixed line.
    pub persona_dialogue: bool,
    /// `ShowOffDialogue[index]` when the original indexes that array.
    pub show_off_dialogue_index: Option<usize>,
    pub socialized: bool,
    /// `Student.Reputation.PendingRep` and `Student.PendingRep` gain.
    pub reputation_gain: f32,
    /// `Student.RepBonus` after `CalculateRepBonus`.
    pub rep_bonus: i32,
    /// `StudentFriendships[StudentID]` change.
    pub friendship_delta: i32,
    /// `Yandere.Inventory.Money` change.
    pub money_delta: f32,
    /// `ConversationGlobals.SetTopicDiscovered(topic, true)`.
    pub topic_discovered: Option<i32>,
    /// `StudentManager.SetTopicLearnedByStudent(topic, student, value)`.
    pub topic_learned: Option<(i32, usize, bool)>,
    /// `NotificationManager.DisplayNotification` calls.
    pub notifications: Vec<&'static str>,
    pub complimented: bool,
    pub showed_off: bool,
    pub gifted: bool,
    pub returned_to_menu: bool,
    pub selected: Option<usize>,
    pub buttons: Option<SocialButtons>,
    /// `UpdateHairPhase`.
    pub hair_phase: Option<i32>,
}

/// Result of `SocialScript.CheckFriendStatus`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SocialFriendTick {
    pub friendship: i32,
    pub clamped: bool,
    pub befriended: bool,
    pub student_photographed: bool,
    pub student_befriended: bool,
    pub police_new_friends_delta: i32,
    pub yandere_friends_delta: i32,
    pub friend: bool,
    pub new_friend: bool,
    pub turn_outlines_green: bool,
    pub hide_shadows: bool,
    pub notification: Option<&'static str>,
}

/// Port of `SocialScript`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SocialState {
    /// `StudentFriendships`, indexed like the original.
    pub friendships: Vec<i32>,
    pub spoke_negative: Vec<bool>,
    pub spoke_positive: Vec<bool>,
    pub complimented: Vec<bool>,
    pub showed_off: Vec<bool>,
    pub gifted: Vec<bool>,
    /// `StudentThresholds`, indexed like the original.
    pub thresholds: Vec<f32>,
    pub tutorial: bool,
    pub show: bool,
    pub complimenting: bool,
    pub showing_off: bool,
    pub socialized: bool,
    pub selected: usize,
    pub column: usize,
    pub row: usize,
    pub patience: f32,
    pub time_scale: f32,
    pub panel_alpha: f32,
}

impl Default for SocialState {
    fn default() -> Self {
        Self {
            friendships: vec![0; SOCIAL_ARRAY_LEN],
            spoke_negative: vec![false; SOCIAL_ARRAY_LEN],
            spoke_positive: vec![false; SOCIAL_ARRAY_LEN],
            complimented: vec![false; SOCIAL_ARRAY_LEN],
            showed_off: vec![false; SOCIAL_ARRAY_LEN],
            gifted: vec![false; SOCIAL_ARRAY_LEN],
            thresholds: vec![DEFAULT_FRIENDSHIP_THRESHOLD; SOCIAL_ARRAY_LEN],
            tutorial: false,
            show: false,
            complimenting: false,
            showing_off: false,
            socialized: false,
            selected: 1,
            column: 1,
            row: 1,
            patience: 0.0,
            time_scale: 1.0,
            panel_alpha: 0.0,
        }
    }
}

impl SocialState {
    pub fn new() -> Self {
        Self::default()
    }

    /// `SocialScript.Start`.
    pub fn start(&mut self) {
        for i in 1..SOCIAL_ARRAY_LEN {
            self.friendships[i] = student_globals::get_student_friendship(i as i32);
        }
        if !game_globals::eighties() {
            self.thresholds[4] = 0.25;
            self.thresholds[39] = 0.25;
        }
        self.tutorial = game_globals::kokona_tutorial();
    }

    /// `SocialScript.UpdateButtons`.
    pub fn update_buttons(
        &mut self,
        student: &SocialStudent,
        class: &SocialClass,
        world: &SocialWorld,
    ) -> SocialButtons {
        let id = student.student_id;
        let mut buttons = SocialButtons::default();

        buttons.bar_scale = self.friendships[id] as f32 * 0.01;
        buttons.divider_x = -850.0 + 1700.0 * self.thresholds[id];
        buttons.acquaintance_x = -850.0 + 1700.0 * self.thresholds[id] * 0.5;
        buttons.friend_x = (buttons.divider_x + 850.0) * 0.5 + 2.0;

        if self.tutorial {
            self.spoke_negative[id] = true;
            self.spoke_positive[id] = true;
            self.complimented[id] = true;
            self.showed_off[id] = true;
            self.gifted[id] = true;
        }

        buttons.alphas[1] = if self.spoke_negative[id] { 0.5 } else { 1.0 };
        buttons.alphas[2] = if self.spoke_positive[id] { 0.5 } else { 1.0 };
        buttons.alphas[3] = if self.complimented[id] { 0.5 } else { 1.0 };
        buttons.alphas[4] = if self.showed_off[id] { 0.5 } else { 1.0 };
        buttons.alphas[5] = if self.gifted[id] || world.money < 5.0 {
            0.5
        } else {
            1.0
        };

        buttons.multiplier = 1;
        if world.panties_equipped == 3 {
            buttons.checkmarks[1] = true;
            buttons.multiplier += 1;
        }
        if class.social_bonus > 0 {
            buttons.checkmarks[2] = true;
            buttons.multiplier += 1;
        }
        if student.chameleon {
            buttons.checkmarks[3] = true;
            buttons.multiplier += 1;
        }
        if (student.male && class.seduction + class.seduction_bonus > 0) || class.seduction == 5 {
            buttons.checkmarks[4] = true;
            buttons.multiplier += 1;
        }

        buttons.psychology_label = (class.psychology_grade + class.psychology_bonus).to_string();
        buttons.multiplier += class.psychology_grade + class.psychology_bonus;

        buttons
    }

    /// `TalkingScript.CalculateRepBonus`, called before every social reward.
    pub fn calculate_rep_bonus(
        &self,
        student: &SocialStudent,
        class: &SocialClass,
        world: &SocialWorld,
        showing_off: bool,
        selected: usize,
    ) -> i32 {
        let mut bonus = 0;
        if world.panties_equipped == 3 {
            bonus += 1;
        }
        if (student.male && class.seduction + class.seduction_bonus > 0) || class.seduction == 5 {
            bonus += 1;
        }
        if class.social_bonus > 0 {
            bonus += 1;
        }
        if student.chameleon {
            bonus += 1;
        }
        bonus += class.psychology_grade + class.psychology_bonus;

        if !showing_off && selected == 5 {
            match world.money_opinion {
                1 => bonus -= 1,
                2 => bonus += 1,
                _ => {}
            }
        }

        bonus
    }

    fn return_to_main_menu(&mut self) -> bool {
        self.complimenting = false;
        self.showing_off = false;
        true
    }

    /// Compliment submenu confirmation.  `selected` is the persona grid index
    /// (`Column + (Row - 1) * 3`, 1..18).
    pub fn compliment(
        &mut self,
        student: &SocialStudent,
        class: &SocialClass,
        world: &SocialWorld,
        selected: usize,
    ) -> SocialTick {
        let id = student.student_id;
        if self.complimented[id] {
            return SocialTick::default();
        }

        let mut tick = SocialTick {
            complimented: true,
            returned_to_menu: self.return_to_main_menu(),
            selected: Some(3),
            socialized: true,
            ..Default::default()
        };

        if selected == student.persona as usize {
            let rep_bonus = self.calculate_rep_bonus(student, class, world, false, selected);
            tick.rep_bonus = rep_bonus;
            tick.reputation_gain = 1.0 + rep_bonus as f32;
            if !world.eighties && id == 41 {
                tick.dialogue = Some("Oh? Thanks.");
            } else if student.traumatized {
                tick.dialogue = Some("...huh? ...uh...yeah...thanks...");
            } else {
                tick.persona_dialogue = true;
            }
        } else {
            tick.dialogue = Some("Uh...okay.");
        }

        self.complimented[id] = true;
        self.selected = 3;
        tick.buttons = Some(self.update_buttons(student, class, world));
        tick
    }

    /// Show-off submenu confirmation.  `selected` is the school subject
    /// (1 = Biology, 2 = Chemistry, 3 = Language, 4 = Physical, 5 = Psychology).
    pub fn show_off(
        &mut self,
        student: &SocialStudent,
        class: &SocialClass,
        world: &SocialWorld,
        selected: usize,
    ) -> SocialTick {
        let id = student.student_id;
        if self.showed_off[id] {
            return SocialTick::default();
        }

        let grade = match selected {
            1 => class.biology_grade + class.biology_bonus,
            2 => class.chemistry_grade + class.chemistry_bonus,
            3 => class.language_grade + class.language_bonus,
            4 => class.physical_grade + class.physical_bonus,
            5 => class.psychology_grade + class.psychology_bonus,
            _ => 0,
        };
        let rep_bonus = self.calculate_rep_bonus(student, class, world, true, selected);
        let mut tick = SocialTick {
            rep_bonus,
            showed_off: true,
            returned_to_menu: self.return_to_main_menu(),
            selected: Some(4),
            socialized: true,
            ..Default::default()
        };

        if !world.eighties && id == 41 {
            tick.dialogue = Some(if grade > 0 {
                "Quite impressive."
            } else {
                "Seems incorrect."
            });
        } else {
            tick.show_off_dialogue_index = Some(grade.max(0) as usize);
        }

        if grade > 0 {
            tick.friendship_delta = grade - 1;
            self.friendships[id] += grade - 1;
            tick.reputation_gain = 1.0 + rep_bonus as f32;
        }

        self.showed_off[id] = true;
        self.selected = 4;
        tick.buttons = Some(self.update_buttons(student, class, world));
        tick
    }

    /// "Give Money" confirmation.
    pub fn give_gift(
        &mut self,
        student: &SocialStudent,
        class: &SocialClass,
        world: &SocialWorld,
    ) -> SocialTick {
        let id = student.student_id;
        if self.gifted[id] || world.money < 5.0 {
            return SocialTick::default();
        }

        let rep_bonus = self.calculate_rep_bonus(student, class, world, false, 5);
        let mut tick = SocialTick {
            rep_bonus,
            reputation_gain: 1.0 + rep_bonus as f32,
            money_delta: -5.0,
            gifted: true,
            socialized: true,
            notifications: vec!["Opinion"],
            ..Default::default()
        };

        tick.dialogue = Some(if student.club == ClubType::Delinquent {
            "...hm. Sure, I'll take it. ...thanks."
        } else if !world.eighties && id == 41 {
            "Such generosity."
        } else {
            "Oh, wow! Thanks! That's really generous of you!"
        });

        if !conversation_globals::get_topic_discovered(25) {
            conversation_globals::set_topic_discovered(25, true);
            tick.topic_discovered = Some(25);
            tick.notifications.insert(0, "Topic");
        }
        tick.topic_learned = Some((25, id, true));

        self.gifted[id] = true;
        tick.buttons = Some(self.update_buttons(student, class, world));
        tick
    }

    /// `SocialScript.CheckFriendStatus`.
    pub fn check_friend_status(&mut self, student: &mut SocialStudent) -> SocialFriendTick {
        let id = student.student_id;
        let mut tick = SocialFriendTick {
            friendship: self.friendships[id],
            ..Default::default()
        };

        if self.friendships[id] > 100 {
            self.friendships[id] = 100;
            tick.friendship = 100;
            tick.clamped = true;
        }

        if !student.friend && self.friendships[id] as f32 >= 100.0 * self.thresholds[id] * 0.999 {
            tick.befriended = true;
            tick.student_photographed = true;
            tick.student_befriended = true;
            tick.police_new_friends_delta = 1;
            tick.yandere_friends_delta = 1;
            tick.friend = true;
            tick.new_friend = true;
            tick.turn_outlines_green = true;
            tick.hide_shadows = true;
            tick.notification = Some("Student Befriended!");
            student.friend = true;
            student.new_friend = true;
        } else {
            tick.friend = student.friend;
            tick.new_friend = student.new_friend;
        }

        tick
    }

    /// `SocialScript.SaveFriendships`.
    pub fn save_friendships(&self) {
        for i in 1..SOCIAL_ARRAY_LEN {
            student_globals::set_student_friendship(i as i32, self.friendships[i]);
        }
    }

    /// Main-menu / submenu navigation: Down.
    pub fn tap_down(&mut self) {
        if self.complimenting {
            self.row += 1;
            if self.row > 6 {
                self.row = 1;
            }
            self.update_highlight();
        } else if self.showing_off {
            self.selected += 1;
            if self.selected > 5 {
                self.selected = 1;
            }
        } else {
            self.selected += 1;
            if self.selected > 6 {
                self.selected = 1;
            }
        }
    }

    /// Main-menu / submenu navigation: Up.
    pub fn tap_up(&mut self) {
        if self.complimenting {
            if self.row == 1 {
                self.row = 6;
            } else {
                self.row -= 1;
            }
            self.update_highlight();
        } else if self.showing_off {
            if self.selected == 1 {
                self.selected = 5;
            } else {
                self.selected -= 1;
            }
        } else if self.selected == 1 {
            self.selected = 6;
        } else {
            self.selected -= 1;
        }
    }

    /// Compliment submenu navigation: Right.
    pub fn tap_right(&mut self) {
        if self.complimenting {
            self.column += 1;
            if self.column > 3 {
                self.column = 1;
            }
            self.update_highlight();
        }
    }

    /// Compliment submenu navigation: Left.
    pub fn tap_left(&mut self) {
        if self.complimenting {
            if self.column == 1 {
                self.column = 3;
            } else {
                self.column -= 1;
            }
            self.update_highlight();
        }
    }

    /// `SocialScript.UpdateHighlight`.
    pub fn update_highlight(&mut self) {
        self.selected = self.column + (self.row - 1) * 3;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::prefs;

    fn fresh() -> SocialState {
        prefs::reset();
        game_globals::set_profile(1);
        game_globals::set_eighties(false);
        game_globals::set_kokona_tutorial(false);
        conversation_globals::set_topic_discovered(25, false);
        SocialState::new()
    }

    fn social_student(id: usize) -> SocialStudent {
        SocialStudent {
            student_id: id,
            ..Default::default()
        }
    }

    #[test]
    fn start_loads_friendships_and_special_thresholds() {
        let mut social = fresh();
        student_globals::set_student_friendship(4, 42);
        student_globals::set_student_friendship(39, 7);
        game_globals::set_kokona_tutorial(true);

        social.start();

        assert_eq!(social.friendships[4], 42);
        assert_eq!(social.friendships[39], 7);
        assert_eq!(social.thresholds[4], 0.25);
        assert_eq!(social.thresholds[39], 0.25);
        assert_eq!(social.thresholds[5], DEFAULT_FRIENDSHIP_THRESHOLD);
        assert!(social.tutorial);

        let mut eighties = fresh();
        game_globals::set_eighties(true);
        eighties.start();
        assert_eq!(eighties.thresholds[4], DEFAULT_FRIENDSHIP_THRESHOLD);
    }

    #[test]
    fn update_buttons_computes_bar_alphas_and_multiplier() {
        let mut social = fresh();
        social.friendships[4] = 50;
        social.spoke_negative[4] = true;
        social.complimented[4] = true;
        social.showed_off[4] = true;

        let class = SocialClass {
            psychology_grade: 2,
            psychology_bonus: 1,
            social_bonus: 1,
            seduction: 5,
            ..Default::default()
        };
        let world = SocialWorld {
            panties_equipped: 3,
            money: 10.0,
            ..Default::default()
        };
        let mut student = social_student(4);
        student.male = true;
        student.chameleon = true;

        let buttons = social.update_buttons(&student, &class, &world);

        assert_eq!(buttons.bar_scale, 0.5);
        assert_eq!(buttons.divider_x, 0.0);
        assert_eq!(buttons.acquaintance_x, -425.0);
        assert_eq!(buttons.friend_x, 427.0);
        assert_eq!(buttons.alphas[1], 0.5);
        assert_eq!(buttons.alphas[2], 1.0);
        assert_eq!(buttons.alphas[3], 0.5);
        assert_eq!(buttons.alphas[4], 0.5);
        assert_eq!(buttons.alphas[5], 1.0);
        assert_eq!(buttons.checkmarks, [false, true, true, true, true]);
        assert_eq!(buttons.multiplier, 1 + 1 + 1 + 1 + 1 + 3);
        assert_eq!(buttons.psychology_label, "3");
    }

    #[test]
    fn tutorial_marks_every_social_action_as_used() {
        let mut social = fresh();
        social.tutorial = true;
        let world = SocialWorld::default();

        let buttons = social.update_buttons(&social_student(6), &SocialClass::default(), &world);

        assert!(social.spoke_negative[6]);
        assert!(social.spoke_positive[6]);
        assert!(social.complimented[6]);
        assert!(social.showed_off[6]);
        assert!(social.gifted[6]);
        assert_eq!(buttons.alphas[1], 0.5);
        assert_eq!(buttons.alphas[5], 0.5);
    }

    #[test]
    fn compliment_matching_persona_gives_reputation() {
        let mut social = fresh();
        let mut student = social_student(3);
        student.persona = PersonaType::Heroic;
        let class = SocialClass {
            psychology_grade: 2,
            ..Default::default()
        };
        let world = SocialWorld::default();

        let tick = social.compliment(&student, &class, &world, 3);

        assert_eq!(tick.rep_bonus, 2);
        assert_eq!(tick.reputation_gain, 3.0);
        assert!(tick.persona_dialogue);
        assert!(tick.complimented);
        assert!(tick.socialized);
        assert!(tick.returned_to_menu);
        assert_eq!(tick.selected, Some(3));
        assert!(social.complimented[3]);
        assert!(!social.complimenting);
        assert!(tick.buttons.is_some());
    }

    #[test]
    fn compliment_wrong_persona_only_says_okay() {
        let mut social = fresh();
        let mut student = social_student(3);
        student.persona = PersonaType::Heroic;

        let tick = social.compliment(
            &student,
            &SocialClass::default(),
            &SocialWorld::default(),
            4,
        );

        assert_eq!(tick.dialogue, Some("Uh...okay."));
        assert_eq!(tick.reputation_gain, 0.0);
        assert!(tick.complimented);
    }

    #[test]
    fn compliment_special_student_41_and_traumatized_lines() {
        let mut social = fresh();
        let mut student = social_student(41);
        student.persona = PersonaType::Heroic;
        let tick = social.compliment(
            &student,
            &SocialClass::default(),
            &SocialWorld::default(),
            3,
        );
        assert_eq!(tick.dialogue, Some("Oh? Thanks."));

        let mut social = fresh();
        let mut student = social_student(5);
        student.persona = PersonaType::Heroic;
        student.traumatized = true;
        let tick = social.compliment(
            &student,
            &SocialClass::default(),
            &SocialWorld::default(),
            3,
        );
        assert_eq!(tick.dialogue, Some("...huh? ...uh...yeah...thanks..."));
    }

    #[test]
    fn show_off_grade_increases_friendship_and_reputation() {
        let mut social = fresh();
        let student = social_student(7);
        let class = SocialClass {
            biology_grade: 3,
            biology_bonus: 1,
            ..Default::default()
        };

        let tick = social.show_off(&student, &class, &SocialWorld::default(), 1);

        assert_eq!(tick.friendship_delta, 3);
        assert_eq!(social.friendships[7], 3);
        assert_eq!(tick.show_off_dialogue_index, Some(4));
        assert_eq!(tick.reputation_gain, 1.0);
        assert!(tick.showed_off);
        assert_eq!(tick.selected, Some(4));
    }

    #[test]
    fn show_off_zero_grade_has_special_student_dialogue() {
        let mut social = fresh();
        let student = social_student(41);
        let tick = social.show_off(
            &student,
            &SocialClass::default(),
            &SocialWorld::default(),
            1,
        );
        assert_eq!(tick.dialogue, Some("Seems incorrect."));
        assert_eq!(tick.friendship_delta, 0);
        assert_eq!(tick.reputation_gain, 0.0);
    }

    #[test]
    fn give_gift_spends_money_and_learns_money_topic() {
        let mut social = fresh();
        let student = social_student(12);
        let world = SocialWorld {
            money: 10.0,
            money_opinion: 2,
            ..Default::default()
        };

        let tick = social.give_gift(&student, &SocialClass::default(), &world);

        assert_eq!(tick.money_delta, -5.0);
        assert_eq!(tick.topic_discovered, Some(25));
        assert_eq!(tick.topic_learned, Some((25, 12, true)));
        assert_eq!(tick.notifications, vec!["Topic", "Opinion"]);
        assert_eq!(tick.rep_bonus, 1);
        assert_eq!(tick.reputation_gain, 2.0);
        assert!(conversation_globals::get_topic_discovered(25));
        assert!(social.gifted[12]);

        let second = social.give_gift(&student, &SocialClass::default(), &world);
        assert_eq!(second, SocialTick::default());

        let broke = social.give_gift(
            &social_student(13),
            &SocialClass::default(),
            &SocialWorld {
                money: 4.99,
                ..Default::default()
            },
        );
        assert_eq!(broke, SocialTick::default());

        let known = social.give_gift(
            &social_student(14),
            &SocialClass::default(),
            &SocialWorld {
                money: 10.0,
                ..Default::default()
            },
        );
        assert_eq!(known.topic_discovered, None);
        assert_eq!(known.notifications, vec!["Opinion"]);
    }

    #[test]
    fn check_friend_status_befriends_at_threshold() {
        let mut social = fresh();
        social.friendships[4] = 50;
        let mut student = social_student(4);

        let tick = social.check_friend_status(&mut student);

        assert!(tick.befriended);
        assert_eq!(tick.friendship, 50);
        assert_eq!(tick.police_new_friends_delta, 1);
        assert_eq!(tick.yandere_friends_delta, 1);
        assert_eq!(tick.notification, Some("Student Befriended!"));
        assert!(tick.student_photographed);
        assert!(tick.turn_outlines_green);
        assert!(student.friend);
        assert!(student.new_friend);
    }

    #[test]
    fn check_friend_status_clamps_friendship_above_one_hundred() {
        let mut social = fresh();
        social.friendships[8] = 120;
        let mut student = social_student(8);

        let tick = social.check_friend_status(&mut student);

        assert!(tick.clamped);
        assert_eq!(social.friendships[8], 100);
        assert_eq!(tick.friendship, 100);
    }

    #[test]
    fn save_friendships_writes_globals() {
        let social = {
            let mut social = fresh();
            social.friendships[4] = 42;
            social.friendships[5] = 7;
            social
        };

        social.save_friendships();

        assert_eq!(student_globals::get_student_friendship(4), 42);
        assert_eq!(student_globals::get_student_friendship(5), 7);
    }

    #[test]
    fn navigation_wraps_and_updates_the_compliment_highlight() {
        let mut social = fresh();

        social.tap_up();
        assert_eq!(social.selected, 6);
        social.tap_down();
        assert_eq!(social.selected, 1);

        social.complimenting = true;
        social.tap_down();
        assert_eq!(social.row, 2);
        assert_eq!(social.selected, 4);
        social.tap_right();
        assert_eq!(social.column, 2);
        assert_eq!(social.selected, 5);
        social.tap_up();
        social.tap_up();
        assert_eq!(social.row, 6);
        assert_eq!(social.selected, 17);
    }
}
