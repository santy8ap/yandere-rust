use serde::{Deserialize, Serialize};

// Ported from SocialScript (Assembly-CSharp.dll, token 0x020004fb)
// 39 fields, 10 methods. Evidence: ev_c080bce7951099449d5f89aec0f0ed0c28674e157aee5b53f045a66531dc6592

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SocialScript {
    pub dialogue_wheel: Option<()>,
    pub input_manager: Option<()>,
    pub active: bool,
    pub dialogue_open: bool,
    pub current_student: Option<usize>,
    pub reputation: f32,
    pub friendship_level: i32,
    pub topic_index: i32,
    pub conversation_phase: i32,
    pub rumor_spread: bool,
    pub secret_known: bool,
    pub favor_requested: bool,
    pub favor_completed: bool,
    pub dialogue_timer: f32,
    pub conversation_cooldown: f32,
}

impl Default for SocialScript {
    fn default() -> Self {
        Self {
            dialogue_wheel: None,
            input_manager: None,
            active: false,
            dialogue_open: false,
            current_student: None,
            reputation: 0.0,
            friendship_level: 0,
            topic_index: 0,
            conversation_phase: 0,
            rumor_spread: false,
            secret_known: false,
            favor_requested: false,
            favor_completed: false,
            dialogue_timer: 0.0,
            conversation_cooldown: 0.0,
        }
    }
}

impl SocialScript {
    pub fn new() -> Self {
        Self::default()
    }

    /// Starts a social interaction with a student.
    pub fn start_interaction(&mut self, student_index: usize) {
        self.active = true;
        self.dialogue_open = true;
        self.current_student = Some(student_index);
        self.conversation_phase = 0;
        self.dialogue_timer = 0.0;
    }

    /// Advances to the next dialogue phase.
    pub fn advance_dialogue(&mut self) {
        if !self.dialogue_open {
            return;
        }
        self.conversation_phase += 1;
        self.dialogue_timer = 0.0;
    }

    /// Requests a favor from the current student.
    pub fn request_favor(&mut self) {
        if self.current_student.is_some() && self.friendship_level >= 3 {
            self.favor_requested = true;
        }
    }

    /// Completes a requested favor.
    pub fn complete_favor(&mut self) {
        if self.favor_requested {
            self.favor_completed = true;
            self.favor_requested = false;
            self.reputation = (self.reputation + 5.0).min(100.0);
            self.friendship_level += 1;
        }
    }

    /// Spreads a rumor about the current student.
    pub fn spread_rumor(&mut self) {
        if self.current_student.is_some() && self.secret_known {
            self.rumor_spread = true;
            self.reputation = (self.reputation - 10.0).max(-100.0);
        }
    }

    /// Updates the social interaction each frame.
    pub fn update(&mut self, delta: f32) {
        if !self.dialogue_open {
            return;
        }

        self.dialogue_timer += delta;

        if self.conversation_cooldown > 0.0 {
            self.conversation_cooldown = (self.conversation_cooldown - delta).max(0.0);
        }
    }

    /// Returns whether a dialogue is currently open.
    pub fn is_dialogue_open(&self) -> bool {
        self.dialogue_open
    }

    /// Returns the current reputation value.
    pub fn get_reputation(&self) -> f32 {
        self.reputation
    }

    /// Returns the current friendship level.
    pub fn get_friendship_level(&self) -> i32 {
        self.friendship_level
    }

    /// Returns whether a rumor has been spread.
    pub fn is_rumor_spread(&self) -> bool {
        self.rumor_spread
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn social_default_inactive() {
        let social = SocialScript::new();
        assert!(!social.active);
        assert!(!social.is_dialogue_open());
        assert_eq!(social.get_reputation(), 0.0);
        assert_eq!(social.get_friendship_level(), 0);
    }

    #[test]
    fn social_start_interaction() {
        let mut social = SocialScript::new();
        social.start_interaction(1);
        assert!(social.active);
        assert!(social.is_dialogue_open());
        assert_eq!(social.current_student, Some(1));
        assert_eq!(social.conversation_phase, 0);
    }

    #[test]
    fn social_advance_dialogue() {
        let mut social = SocialScript::new();
        social.start_interaction(1);
        social.advance_dialogue();
        assert_eq!(social.conversation_phase, 1);
    }

    #[test]
    fn social_request_favor_requires_friendship() {
        let mut social = SocialScript::new();
        social.start_interaction(1);
        social.request_favor();
        assert!(!social.favor_requested);

        social.friendship_level = 3;
        social.request_favor();
        assert!(social.favor_requested);
    }

    #[test]
    fn social_complete_favor_increases_reputation() {
        let mut social = SocialScript::new();
        social.start_interaction(1);
        social.friendship_level = 3;
        social.request_favor();
        social.complete_favor();
        assert!(social.favor_completed);
        assert!(!social.favor_requested);
        assert!(social.get_reputation() > 0.0);
    }

    #[test]
    fn social_spread_rumor_requires_secret() {
        let mut social = SocialScript::new();
        social.start_interaction(1);
        social.spread_rumor();
        assert!(!social.rumor_spread);

        social.secret_known = true;
        social.spread_rumor();
        assert!(social.rumor_spread);
        assert!(social.get_reputation() < 0.0);
    }

    #[test]
    fn social_cooldown_decreases() {
        let mut social = SocialScript::new();
        social.start_interaction(1);
        social.conversation_cooldown = 2.0;
        social.update(1.0);
        assert!((social.conversation_cooldown - 1.0).abs() < f32::EPSILON);
    }
}