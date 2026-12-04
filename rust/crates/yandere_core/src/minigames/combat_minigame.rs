use crate::math::lerp;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum CombatMinigameButton {
    Attack = 1,
    Block = 2,
    Dodge = 3,
    Grapple = 4,
}

impl CombatMinigameButton {
    pub fn from_index(index: usize) -> Option<Self> {
        match index {
            1 => Some(Self::Attack),
            2 => Some(Self::Block),
            3 => Some(Self::Dodge),
            4 => Some(Self::Grapple),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum CombatMinigameSound {
    Hit,
    Block,
    DodgeSuccess,
    Fail,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct CombatMinigameTick {
    pub scale: f32,
    pub timer: f32,
    pub progress: Option<i32>,
    pub health: Option<f32>,
    pub opponent_health: Option<f32>,
    pub attack_button: Option<CombatMinigameButton>,
    pub defense_button: Option<CombatMinigameButton>,
    pub button_prompt_shown: Option<CombatMinigameButton>,
    pub button_prompt_hidden: Option<CombatMinigameButton>,
    pub attack_hit: bool,
    pub attack_blocked: bool,
    pub attack_dodged: bool,
    pub stun_active: Option<bool>,
    pub knockdown: bool,
    pub victory: bool,
    pub defeat: bool,
    pub sound: Option<CombatMinigameSound>,
    pub notification: Option<&'static str>,
    pub ended: bool,
    pub practice_mode: Option<bool>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CombatMinigame {
    pub current_attack_button: Option<CombatMinigameButton>,
    pub current_defense_button: Option<CombatMinigameButton>,
    pub health: f32,
    pub max_health: f32,
    pub opponent_health: f32,
    pub opponent_max_health: f32,
    pub difficulty: f32,
    pub strength: i32,
    pub practice: bool,
    pub stealth: bool,
    pub already_did_slow_mo: bool,
    pub break_weapon: bool,
    pub ping_pong: bool,
    pub blur: bool,
    pub hide: bool,
    pub loop_anim: bool,
    pub effect_phase: i32,
    pub loop_phase: i32,
    pub attack_timer: f32,
    pub anim_speed: f32,
    pub distance: f32,
    pub timer: f32,
    pub loop_start: f32,
    pub loop_end: f32,
    pub only_default: i32,
    pub button_prompts: [bool; 5],
    pub button_alphas: [f32; 5],
    pub show_ui: bool,
    pub victim_anim_name: String,
    pub anim_name: String,
    pub camera_distance: f32,
    pub shake_factor: f32,
    pub stamina: f32,
    pub stamina_recovery_rate: f32,
    pub combo_count: i32,
    pub last_hit_time: f32,
    pub victory: bool,
    pub defeat: bool,
}

impl Default for CombatMinigame {
    fn default() -> Self {
        Self {
            current_attack_button: None,
            current_defense_button: None,
            health: 100.0,
            max_health: 100.0,
            opponent_health: 100.0,
            opponent_max_health: 100.0,
            difficulty: 1.0,
            strength: 1,
            practice: false,
            stealth: false,
            already_did_slow_mo: false,
            break_weapon: false,
            ping_pong: false,
            blur: false,
            hide: false,
            loop_anim: false,
            effect_phase: 0,
            loop_phase: 0,
            attack_timer: 0.0,
            anim_speed: 1.0,
            distance: 0.0,
            timer: 0.0,
            loop_start: 0.0,
            loop_end: 1.0,
            only_default: 0,
            button_prompts: [false; 5],
            button_alphas: [0.0; 5],
            show_ui: false,
            victim_anim_name: String::new(),
            anim_name: String::new(),
            camera_distance: 3.0,
            shake_factor: 0.0,
            stamina: 100.0,
            stamina_recovery_rate: 10.0,
            combo_count: 0,
            last_hit_time: 0.0,
            victory: false,
            defeat: false,
        }
    }
}

impl CombatMinigame {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn start(&mut self, opponent_health: f32, difficulty: f32, practice: bool) {
        self.current_attack_button = None;
        self.current_defense_button = None;
        self.victory = false;
        self.defeat = false;
        self.health = self.max_health;
        self.opponent_health = opponent_health;
        self.opponent_max_health = opponent_health;
        self.difficulty = difficulty.clamp(0.5, 3.0);
        self.practice = practice;
        self.stealth = false;
        self.already_did_slow_mo = false;
        self.break_weapon = false;
        self.ping_pong = false;
        self.blur = false;
        self.hide = false;
        self.loop_anim = false;
        self.effect_phase = 0;
        self.loop_phase = 0;
        self.attack_timer = 0.0;
        self.anim_speed = 1.0;
        self.distance = 0.0;
        self.timer = 0.0;
        self.loop_start = 0.0;
        self.loop_end = 1.0;
        self.only_default = 0;
        self.button_prompts = [false; 5];
        self.button_alphas = [0.0; 5];
        self.show_ui = true;
        self.victim_anim_name = String::new();
        self.anim_name = String::new();
        self.camera_distance = 3.0;
        self.shake_factor = 0.0;
        self.stamina = 100.0;
        self.stamina_recovery_rate = 10.0;
        self.combo_count = 0;
        self.last_hit_time = 0.0;
    }

    pub fn update(
        &mut self,
        delta: f32,
        attack_input: Option<CombatMinigameButton>,
        defense_input: Option<CombatMinigameButton>,
        random_attack: usize,
        random_defense: usize,
    ) -> CombatMinigameTick {
        let mut tick = CombatMinigameTick::default();

        if !self.show_ui {
            return tick;
        }

        self.timer += delta;
        tick.timer = self.timer;

        self.stamina = (self.stamina + self.stamina_recovery_rate * delta).min(100.0);

        if self.effect_phase == 0 && self.current_attack_button.is_none() {
            self.choose_attack_button(random_attack);
            tick.button_prompt_shown = self.current_attack_button;
        }

        if self.attack_timer > 0.0 {
            self.attack_timer -= delta;
            if self.attack_timer <= 0.0 {
                self.resolve_attack(attack_input, defense_input, &mut tick);
            }
        }

        if self.opponent_health <= 0.0 {
            self.victory = true;
            tick.victory = true;
            tick.notification = Some("Victory!");
            self.end(&mut tick);
            return tick;
        }

        if self.health <= 0.0 {
            self.defeat = true;
            tick.defeat = true;
            tick.notification = Some("Defeat!");
            self.end(&mut tick);
            return tick;
        }

        if self.practice {
            tick.practice_mode = Some(true);
        }

        tick.health = Some(self.health);
        tick.opponent_health = Some(self.opponent_health);

        tick
    }

    fn choose_attack_button(&mut self, random_attack: usize) {
        let mut choice = random_attack.clamp(1, 4);
        if Some(choice) == self.current_attack_button.map(|b| b as usize) {
            choice = choice % 4 + 1;
        }
        self.current_attack_button = CombatMinigameButton::from_index(choice);
        self.current_defense_button = None;
        self.attack_timer = 1.0 / self.difficulty;
        self.button_prompts[choice] = true;
        self.button_alphas[choice] = 1.0;
    }

    fn resolve_attack(
        &mut self,
        attack_input: Option<CombatMinigameButton>,
        defense_input: Option<CombatMinigameButton>,
        tick: &mut CombatMinigameTick,
    ) {
        if let Some(attack_btn) = attack_input {
            if Some(attack_btn) == self.current_attack_button {
                if self.stamina >= 10.0 {
                    self.stamina -= 10.0;
                    let damage = 10.0 * self.strength as f32 * self.difficulty;
                    self.opponent_health = (self.opponent_health - damage).max(0.0);
                    self.combo_count += 1;
                    self.last_hit_time = self.timer;
                    tick.attack_hit = true;
                    tick.sound = Some(CombatMinigameSound::Hit);
                    tick.progress = Some(self.combo_count);
                } else {
                    tick.attack_hit = false;
                }
            } else {
                self.combo_count = 0;
                tick.attack_hit = false;
            }
        }

        if let Some(defense_btn) = defense_input {
            self.current_defense_button = Some(defense_btn);
            if defense_btn == CombatMinigameButton::Block {
                if self.stamina >= 5.0 {
                    self.stamina -= 5.0;
                    tick.attack_blocked = true;
                    tick.sound = Some(CombatMinigameSound::Block);
                }
            } else if defense_btn == CombatMinigameButton::Dodge {
                if self.stamina >= 15.0 {
                    self.stamina -= 15.0;
                    tick.attack_dodged = true;
                    tick.sound = Some(CombatMinigameSound::DodgeSuccess);
                }
            }
        }

        self.current_attack_button = None;
        self.current_defense_button = None;
        for i in 1..5 {
            self.button_prompts[i] = false;
            self.button_alphas[i] = 0.0;
        }
    }

    fn end(&mut self, tick: &mut CombatMinigameTick) {
        self.show_ui = false;
        self.button_prompts = [false; 5];
        self.button_alphas = [0.0; 5];
        self.current_attack_button = None;
        self.current_defense_button = None;
        self.attack_timer = 0.0;
        self.combo_count = 0;
        tick.ended = true;
    }

    pub fn take_damage(&mut self, damage: f32) {
        self.health = (self.health - damage).max(0.0);
    }

    pub fn heal(&mut self, amount: f32) {
        self.health = (self.health + amount).min(self.max_health);
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct DatingMinigame {
    pub current_topic: Option<usize>,
    pub topics: Vec<DatingTopic>,
    pub affection: f32,
    pub max_affection: f32,
    pub suitor_name: String,
    pub location: String,
    pub time_remaining: f32,
    pub conversation_stage: i32,
    pub chosen_options: Vec<usize>,
    pub success: bool,
    pub failure: bool,
    pub show_ui: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct DatingTopic {
    pub id: usize,
    pub text: String,
    pub positive_responses: Vec<String>,
    pub negative_responses: Vec<String>,
    pub affection_change: f32,
    pub requires_club: Option<String>,
    pub requires_trait: Option<String>,
}

impl Default for DatingMinigame {
    fn default() -> Self {
        Self {
            current_topic: None,
            topics: Vec::new(),
            affection: 0.0,
            max_affection: 100.0,
            suitor_name: String::new(),
            location: String::new(),
            time_remaining: 300.0,
            conversation_stage: 0,
            chosen_options: Vec::new(),
            success: false,
            failure: false,
            show_ui: false,
        }
    }
}

impl DatingMinigame {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn start(&mut self, suitor: &str, location: &str, topics: Vec<DatingTopic>) {
        self.suitor_name = suitor.to_string();
        self.location = location.to_string();
        self.topics = topics;
        self.affection = 50.0;
        self.time_remaining = 300.0;
        self.conversation_stage = 0;
        self.chosen_options = Vec::new();
        self.success = false;
        self.failure = false;
        self.show_ui = true;
        self.choose_next_topic();
    }

    fn choose_next_topic(&mut self) {
        if let Some(topic) = self.topics.get(self.conversation_stage as usize) {
            self.current_topic = Some(topic.id);
        } else {
            self.current_topic = None;
            if self.affection >= 75.0 {
                self.success = true;
            } else {
                self.failure = true;
            }
        }
    }

    pub fn update(&mut self, delta: f32) -> bool {
        if !self.show_ui || self.success || self.failure {
            return self.success || self.failure;
        }

        self.time_remaining -= delta;
        if self.time_remaining <= 0.0 {
            self.failure = true;
            self.show_ui = false;
            return true;
        }
        false
    }

    pub fn choose_response(&mut self, option_index: usize) -> bool {
        if let Some(topic_id) = self.current_topic {
            if let Some(topic) = self.topics.iter().find(|t| t.id == topic_id) {
                if option_index < topic.positive_responses.len() {
                    self.affection += topic.affection_change.abs();
                    self.chosen_options.push(option_index);
                } else {
                    self.affection -= topic.affection_change.abs();
                    self.chosen_options.push(option_index);
                }
                self.affection = self.affection.clamp(0.0, self.max_affection);
                self.conversation_stage += 1;
                self.choose_next_topic();
                return true;
            }
        }
        false
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PickpocketMinigame {
    pub current_zone: usize,
    pub target_zone: usize,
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
}

impl Default for PickpocketMinigame {
    fn default() -> Self {
        Self {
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
        }
    }
}

impl PickpocketMinigame {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn start(&mut self, item_name: &str, difficulty: f32) {
        self.stolen_item = Some(item_name.to_string());
        self.target_zone = (difficulty * 100.0) as usize % 100;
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

        if pressed {
            self.attempts += 1;
            if self.needle_position >= self.success_zone_start
                && self.needle_position <= self.success_zone_end
            {
                self.success = true;
                self.show_ui = false;
                return true;
            } else if self.attempts >= self.max_attempts {
                self.failure = true;
                self.show_ui = false;
                return true;
            }
        }
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn combat_minigame_basic_flow() {
        let mut game = CombatMinigame::new();
        game.start(100.0, 1.0, false);
        assert!(game.show_ui);
        assert_eq!(game.health, 100.0);
        assert_eq!(game.opponent_health, 100.0);
    }

    #[test]
    fn combat_prompt_survives_frames_and_restart_clears_outcome() {
        let mut game = CombatMinigame::new();
        game.start(10.0, 1.0, false);
        let first = game.update(0.25, None, None, 1, 1);
        assert_eq!(
            first.button_prompt_shown,
            Some(CombatMinigameButton::Attack)
        );
        let waiting = game.update(0.25, None, None, 2, 1);
        assert_eq!(waiting.button_prompt_shown, None);
        assert_eq!(
            game.current_attack_button,
            Some(CombatMinigameButton::Attack)
        );
        let hit = game.update(0.5, Some(CombatMinigameButton::Attack), None, 3, 1);
        assert!(hit.attack_hit);
        assert!(hit.victory);
        game.start(100.0, 1.0, false);
        assert!(!game.victory);
        assert!(!game.defeat);
        assert_eq!(game.current_attack_button, None);
        assert_eq!(game.attack_timer, 0.0);
    }

    #[test]
    fn combat_minigame_attack_hit() {
        let mut game = CombatMinigame::new();
        game.start(100.0, 1.0, false);
        game.current_attack_button = Some(CombatMinigameButton::Attack);
        game.attack_timer = 0.1;

        let tick = game.update(0.2, Some(CombatMinigameButton::Attack), None, 1, 1);
        assert!(tick.attack_hit);
    }

    #[test]
    fn dating_minigame_success_path() {
        let mut game = DatingMinigame::new();
        let topics = vec![
            DatingTopic {
                id: 1,
                text: "Topic 1".to_string(),
                positive_responses: vec!["Yes".to_string()],
                negative_responses: vec!["No".to_string()],
                affection_change: 15.0,
                requires_club: None,
                requires_trait: None,
            },
            DatingTopic {
                id: 2,
                text: "Topic 2".to_string(),
                positive_responses: vec!["Sure".to_string()],
                negative_responses: vec!["Maybe".to_string()],
                affection_change: 15.0,
                requires_club: None,
                requires_trait: None,
            },
        ];
        game.start("Senpai", "Roof", topics);

        for _ in 0..2 {
            game.choose_response(0);
        }

        assert!(game.success);
        assert_eq!(game.affection, 80.0);
    }

    #[test]
    fn pickpocket_minigame_success() {
        let mut game = PickpocketMinigame::new();
        game.start("Phone", 1.0);

        game.needle_position = game.success_zone_start + 1.0;
        let result = game.update(0.1, true);

        assert!(result);
        assert!(game.success);
        assert!(!game.show_ui);
    }
}
