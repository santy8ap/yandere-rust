use serde::{Deserialize, Serialize};

use crate::enums::{ClubType, PersonaType, WeaponType};
use crate::yandere_script::YandereScript;
use crate::student_script::StudentScript;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct NemesisScript {
    pub mission_mode_id: Option<usize>,
    pub cosmetic_id: Option<usize>,
    pub student_id: Option<usize>,
    pub yandere_id: Option<usize>,
    pub yandere_death_clip_id: Option<usize>,
    pub nemesis_uniform_texture_id: Option<usize>,
    pub nemesis_face_texture_id: Option<usize>,
    pub nemesis_eyes_texture_id: Option<usize>,
    pub blood_effect_id: Option<usize>,
    pub nemesis_hair_id: Option<usize>,
    pub knife_id: Option<usize>,
    pub put_on_disguise: bool,
    pub aggressive: bool,
    pub attacking: bool,
    pub chasing: bool,
    pub dodging: bool,
    pub in_view: bool,
    pub dying: bool,
    pub effect_phase: i32,
    pub difficulty: i32,
    pub frame: i32,
    pub id: i32,
    pub original_y_position: f32,
    pub scan_timer: f32,
    pub health: f32,
    pub max_health: f32,
    pub speed: f32,
    pub detection_range: f32,
    pub attack_range: f32,
    pub attack_cooldown: f32,
    pub last_attack_time: f32,
    pub current_target: Option<usize>,
    pub patrol_points: Vec<(f32, f32, f32)>,
    pub current_patrol_index: usize,
    pub is_patrolling: bool,
    pub is_alert: bool,
    pub last_known_player_position: Option<(f32, f32, f32)>,
}

impl Default for NemesisScript {
    fn default() -> Self {
        Self {
            mission_mode_id: None,
            cosmetic_id: None,
            student_id: None,
            yandere_id: None,
            yandere_death_clip_id: None,
            nemesis_uniform_texture_id: None,
            nemesis_face_texture_id: None,
            nemesis_eyes_texture_id: None,
            blood_effect_id: None,
            nemesis_hair_id: None,
            knife_id: None,
            put_on_disguise: false,
            aggressive: false,
            attacking: false,
            chasing: false,
            dodging: false,
            in_view: false,
            dying: false,
            effect_phase: 0,
            difficulty: 1,
            frame: 0,
            id: 0,
            original_y_position: 0.0,
            scan_timer: 0.0,
            health: 100.0,
            max_health: 100.0,
            speed: 5.0,
            detection_range: 15.0,
            attack_range: 2.0,
            attack_cooldown: 1.0,
            last_attack_time: 0.0,
            current_target: None,
            patrol_points: Vec::new(),
            current_patrol_index: 0,
            is_patrolling: true,
            is_alert: false,
            last_known_player_position: None,
        }
    }
}

impl NemesisScript {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn initialize(
        &mut self,
        mission_mode_id: usize,
        cosmetic_id: usize,
        student_id: usize,
        yandere_id: usize,
    ) {
        self.mission_mode_id = Some(mission_mode_id);
        self.cosmetic_id = Some(cosmetic_id);
        self.student_id = Some(student_id);
        self.yandere_id = Some(yandere_id);
    }

    pub fn update(&mut self, delta_time: f32, yandere: &YandereScript, student_manager: &crate::student_manager::StudentManager) {
        if self.dying {
            return;
        }

        self.scan_timer += delta_time;

        if self.scan_timer >= 0.5 {
            self.scan_timer = 0.0;
            self.detect_player(yandere);
        }

        if self.current_target.is_some() {
            self.chase_player(delta_time, yandere);
        } else if self.is_patrolling {
            self.patrol(delta_time);
        }

        if self.attacking {
            self.attack_cooldown -= delta_time;
        }
    }

    fn detect_player(&mut self, yandere: &YandereScript) {
        if let Some(student_id) = self.student_id {
            // In a real implementation, this would check distance and line of sight
            // For now, always detect if yandere is nearby
            self.current_target = Some(0); // Yandere's ID
            self.is_alert = true;
            self.is_patrolling = false;
        }
    }

    fn chase_player(&mut self, delta_time: f32, yandere: &YandereScript) {
        self.chasing = true;
        
        // Move towards player
        // In a real implementation, this would use pathfinding
        
        if self.attack_cooldown <= 0.0 {
            self.attack(yandere);
            self.attack_cooldown = 1.0 / self.difficulty as f32;
        }
    }

    fn patrol(&mut self, delta_time: f32) {
        if self.patrol_points.is_empty() {
            return;
        }

        let target = self.patrol_points[self.current_patrol_index];
        // Move towards patrol point
        // In a real implementation, this would use movement logic
        
        // Check if reached patrol point
        // If so, move to next
        self.current_patrol_index = (self.current_patrol_index + 1) % self.patrol_points.len();
    }

    fn attack(&mut self, yandere: &YandereScript) {
        self.attacking = true;
        self.aggressive = true;
        
        // In a real implementation, this would deal damage
        // yandere.take_damage(25.0);
    }

    pub fn take_damage(&mut self, damage: f32) {
        self.health -= damage;
        if self.health <= 0.0 {
            self.die();
        }
    }

    fn die(&mut self) {
        self.dying = true;
        self.health = 0.0;
        self.chasing = false;
        self.attacking = false;
    }

    pub fn set_patrol_points(&mut self, points: Vec<(f32, f32, f32)>) {
        self.patrol_points = points;
        self.current_patrol_index = 0;
    }

    pub fn set_difficulty(&mut self, difficulty: i32) {
        self.difficulty = difficulty.clamp(1, 10);
        self.speed = 3.0 + difficulty as f32 * 0.5;
        self.detection_range = 10.0 + difficulty as f32 * 2.0;
        self.attack_range = 1.5 + difficulty as f32 * 0.2;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nemesis_basic() {
        let mut nemesis = NemesisScript::new();
        nemesis.initialize(1, 2, 3, 4);
        assert!(nemesis.mission_mode_id.is_some());
        assert!(nemesis.cosmetic_id.is_some());
    }

    #[test]
    fn nemesis_difficulty_scaling() {
        let mut nemesis = NemesisScript::new();
        nemesis.set_difficulty(5);
        assert_eq!(nemesis.difficulty, 5);
        assert!(nemesis.speed > 5.0);
        assert!(nemesis.detection_range > 15.0);
    }

    #[test]
    fn nemesis_take_damage() {
        let mut nemesis = NemesisScript::new();
        nemesis.take_damage(50.0);
        assert_eq!(nemesis.health, 50.0);
        assert!(!nemesis.dying);
        
        nemesis.take_damage(60.0);
        assert!(nemesis.dying);
        assert_eq!(nemesis.health, 0.0);
    }
}