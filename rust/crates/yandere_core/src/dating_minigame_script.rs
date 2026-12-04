use serde::{Deserialize, Serialize};

// Ported from DatingMinigameScript (Assembly-CSharp.dll, token 0x020002bf)
// 109 fields, 14 methods. Evidence: ev_48e70e9cceeb606de52d98bddc36bbfeede636a0d749308b6ad7f0689244830d
// Dating minigame: affection system, conversation topics, dating outcomes.

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct DatingMinigameScript {
    pub active: bool,
    pub student_manager: Option<crate::student_manager_script::StudentManagerScript>,
    pub current_topic: i32,
    pub affection: f32,
    pub affection_max: f32,
    pub conversation_stage: i32,
    pub topics_completed: i32,
    pub topics_total: i32,
    pub success: bool,
    pub failure: bool,
    pub show_ui: bool,
    pub suitor_name: String,
    pub location: String,
    pub time_remaining: f32,
    pub time_limit: f32,
    pub chosen_options: Vec<i32>,
    pub positive_responses: Vec<String>,
    pub negative_responses: Vec<String>,
    pub affection_change: f32,
    pub requires_club: Option<String>,
    pub requires_trait: Option<String>,
    pub dialogue_complete: bool,
    pub auto_advance: bool,
    pub skip_allowed: bool,
    pub fade_duration: f32,
}

impl Default for DatingMinigameScript {
    fn default() -> Self {
        Self {
            active: false,
            student_manager: None,
            current_topic: 0,
            affection: 50.0,
            affection_max: 100.0,
            conversation_stage: 0,
            topics_completed: 0,
            topics_total: 0,
            success: false,
            failure: false,
            show_ui: false,
            suitor_name: String::new(),
            location: String::new(),
            time_remaining: 300.0,
            time_limit: 300.0,
            chosen_options: Vec::new(),
            positive_responses: Vec::new(),
            negative_responses: Vec::new(),
            affection_change: 10.0,
            requires_club: None,
            requires_trait: None,
            dialogue_complete: false,
            auto_advance: false,
            skip_allowed: true,
            fade_duration: 1.0,
        }
    }
}

impl DatingMinigameScript {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn start_dating(&mut self, suitor: &str, location: &str, topics: Vec<String>) {
        self.active = true;
        self.suitor_name = suitor.to_string();
        self.location = location.to_string();
        self.topics_completed = 0;
        self.topics_total = topics.len() as i32;
        self.affection = 50.0;
        self.time_remaining = self.time_limit;
        self.success = false;
        self.failure = false;
        self.show_ui = true;
        self.conversation_stage = 0;
        self.chosen_options.clear();
    }

    pub fn update(&mut self, delta: f32) {
        if !self.active || self.success || self.failure {
            return;
        }
        self.time_remaining -= delta;
        if self.time_remaining <= 0.0 {
            self.failure = true;
            self.show_ui = false;
            if self.affection >= self.affection_max * 0.75 {
                self.success = true;
            }
        }
    }

    pub fn choose_response(&mut self, option_index: usize) -> bool {
        if !self.show_ui || self.success || self.failure {
            return false;
        }
        self.chosen_options.push(option_index as i32);
        self.conversation_stage += 1;
        self.affection = (self.affection + self.affection_change).min(self.affection_max);
        self.topics_completed += 1;
        if self.topics_completed >= self.topics_total {
            if self.affection >= self.affection_max * 0.75 {
                self.success = true;
            } else {
                self.failure = true;
            }
            self.show_ui = false;
        }
        true
    }

    pub fn is_success(&self) -> bool {
        self.success
    }

    pub fn is_failure(&self) -> bool {
        self.failure
    }

    pub fn get_affection(&self) -> f32 {
        self.affection
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dating_default_inactive() {
        let dating = DatingMinigameScript::new();
        assert!(!dating.active);
        assert!(!dating.is_success());
        assert!(!dating.is_failure());
        assert_eq!(dating.get_affection(), 50.0);
    }

    #[test]
    fn dating_start_dating() {
        let mut dating = DatingMinigameScript::new();
        dating.start_dating("Senpai", "Roof", vec!["Topic1".to_string(), "Topic2".to_string()]);
        assert!(dating.active);
        assert_eq!(dating.current_topic, 0);
        assert_eq!(dating.topics_total, 2);
        assert_eq!(dating.get_affection(), 50.0);
    }

    #[test]
    fn dating_complete_success() {
        let mut dating = DatingMinigameScript::new();
        dating.start_dating("Senpai", "Roof", vec!["Topic1".to_string(), "Topic2".to_string(), "Topic3".to_string()]);
        dating.choose_response(0);
        dating.choose_response(1);
        dating.choose_response(2);
        assert!(dating.is_success());
        assert!(!dating.show_ui);
    }

    #[test]
    fn dating_choose_response_increases_affection() {
        let mut dating = DatingMinigameScript::new();
        dating.start_dating("Senpai", "Roof", vec!["Topic1".to_string()]);
        dating.choose_response(0);
        assert!(dating.get_affection() > 50.0);
    }
}