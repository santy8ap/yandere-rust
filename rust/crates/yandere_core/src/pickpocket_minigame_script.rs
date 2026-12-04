use serde::{Deserialize, Serialize};

// Ported from PickpocketMinigameScript (Assembly-CSharp.dll, token 0x02000449)
// 18 fields, 5 methods. Evidence: ev_48e70e9cceeb606de52d98bddc36bbfeede636a0d749308b6ad7f0689244830d
// Pickpocket minigame: needle movement, success zone, attempts system.

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PickpocketMinigameScript {
    pub active: bool,
    pub current_zone: i32,
    pub target_zone: i32,
    pub needle_position: f32,
    pub needle_speed: f32,
    pub needle_direction: i32,
    pub success_zone_start: f32,
    pub success_zone_end: f32,
    pub attempts: i32,
    pub max_attempts: i32,
    pub success: bool,
    pub failure: bool,
    pub show_ui: bool,
    pub stolen_item: Option<String>,
    pub item_name: String,
    pub difficulty: f32,
    pub pressed: bool,
}

impl Default for PickpocketMinigameScript {
    fn default() -> Self {
        Self {
            active: false,
            current_zone: 0,
            target_zone: 0,
            needle_position: 0.0,
            needle_speed: 50.0,
            needle_direction: 1,
            success_zone_start: 0.0,
            success_zone_end: 0.0,
            attempts: 0,
            max_attempts: 3,
            success: false,
            failure: false,
            show_ui: false,
            stolen_item: None,
            item_name: String::new(),
            difficulty: 1.0,
            pressed: false,
        }
    }
}

impl PickpocketMinigameScript {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn start_pickpocket(&mut self, item_name: &str, difficulty: f32) {
        self.active = true;
        self.item_name = item_name.to_string();
        self.difficulty = difficulty;
        self.target_zone = (difficulty * 100.0) as i32 % 100;
        self.success_zone_start = self.target_zone as f32 - 5.0;
        self.success_zone_end = self.target_zone as f32 + 5.0;
        self.needle_position = 0.0;
        self.needle_speed = 30.0 + difficulty * 20.0;
        self.needle_direction = 1;
        self.attempts = 0;
        self.max_attempts = (3.0 / difficulty) as i32;
        self.success = false;
        self.failure = false;
        self.show_ui = true;
        self.stolen_item = None;
    }

    pub fn update(&mut self, delta: f32, pressed: bool) -> bool {
        if !self.show_ui || self.success || self.failure {
            return self.success || self.failure;
        }
        self.needle_position += self.needle_speed * self.needle_direction as f32 * delta;
        if self.needle_position >= 100.0 {
            self.needle_position = 100.0;
            self.needle_direction = -1;
        } else if self.needle_position <= 0.0 {
            self.needle_position = 0.0;
            self.needle_direction = 1;
        }
        if pressed && self.needle_position > 0.0 && self.needle_position < 100.0 {
            self.pressed = true;
            self.attempts += 1;
            if self.needle_position >= self.success_zone_start && self.needle_position <= self.success_zone_end {
                self.success = true;
                self.show_ui = false;
                return true;
            } else if self.attempts >= self.max_attempts {
                self.failure = true;
                self.show_ui = false;
                return true;
            }
        } else {
            self.pressed = false;
        }
        false
    }

    pub fn is_success(&self) -> bool {
        self.success
    }

    pub fn is_failure(&self) -> bool {
        self.failure
    }

    pub fn get_stolen_item(&self) -> Option<&str> {
        self.stolen_item.as_deref()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pickpocket_default_inactive() {
        let pickpocket = PickpocketMinigameScript::new();
        assert!(!pickpocket.active);
        assert!(!pickpocket.is_success());
        assert!(!pickpocket.is_failure());
        assert_eq!(pickpocket.get_stolen_item(), None);
    }

    #[test]
    fn pickpocket_start() {
        let mut pickpocket = PickpocketMinigameScript::new();
        pickpocket.start_pickpocket("Phone", 1.0);
        assert!(pickpocket.active);
        assert_eq!(pickpocket.item_name, "Phone");
        assert_eq!(pickpocket.difficulty, 1.0);
    }

    #[test]
    fn pickpocket_success() {
        let mut pickpocket = PickpocketMinigameScript::new();
        pickpocket.start_pickpocket("Phone", 0.5);
        pickpocket.needle_position = pickpocket.success_zone_start + 1.0;
        let result = pickpocket.update(0.0, true);
        assert!(result);
        assert!(pickpocket.is_success());
        assert!(!pickpocket.show_ui);
    }

    #[test]
    fn pickpocket_failure_after_attempts() {
        let mut pickpocket = PickpocketMinigameScript::new();
        pickpocket.start_pickpocket("Phone", 1.0);
        pickpocket.max_attempts = 1;
        pickpocket.attempts = 0;
        pickpocket.needle_position = 50.0; // Outside success zone
        pickpocket.update(0.0, true);
        assert!(pickpocket.is_failure());
    }
}