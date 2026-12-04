use serde::{Deserialize, Serialize};
use std::collections::HashMap;

use crate::enums::{ClubType, PersonaType, TaskType, TaskStatus};
use crate::yandere_script::YandereScript;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct StudentState {
    pub id: usize,
    pub name: String,
    pub persona: PersonaType,
    pub club: ClubType,
    pub grade: i32,
    pub class: i32,
    pub seat: i32,
    pub reputation: f32,
    pub strength: i32,
    pub sanity: f32,
    pub bloodiness: f32,
    pub is_alive: bool,
    pub is_present: bool,
    pub routine_phase: i32,
    pub current_action: String,
    pub target_student: Option<usize>,
    pub path: Vec<(f32, f32, f32)>,
    pub destination: Option<(f32, f32, f32)>,
    pub interactions_today: Vec<String>,
    pub witnessed_crimes: Vec<usize>,
    pub trust: f32,
    pub fear: f32,
    pub love: f32,
    pub senpai_noticed: bool,
    pub rival_interactions: HashMap<String, i32>,
    pub schedule: HashMap<i32, String>,
    pub locker_number: i32,
    pub shoe_locker_number: i32,
    pub club_activities: Vec<String>,
}

impl Default for StudentState {
    fn default() -> Self {
        Self {
            id: 0,
            name: String::new(),
            persona: PersonaType::None,
            club: ClubType::None,
            grade: 2,
            class: 21,
            seat: 13,
            reputation: 0.0,
            strength: 1,
            sanity: 100.0,
            bloodiness: 0.0,
            is_alive: true,
            is_present: true,
            routine_phase: 0,
            current_action: "Idle".to_string(),
            target_student: None,
            path: Vec::new(),
            destination: None,
            interactions_today: Vec::new(),
            witnessed_crimes: Vec::new(),
            trust: 0.0,
            fear: 0.0,
            love: 0.0,
            senpai_noticed: false,
            rival_interactions: HashMap::new(),
            schedule: HashMap::new(),
            locker_number: 0,
            shoe_locker_number: 0,
            club_activities: Vec::new(),
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct StudentManager {
    pub students: HashMap<usize, StudentState>,
    pub student_list: Vec<usize>,
    pub max_students: usize,
    pub yandere_id: usize,
    pub senpai_id: usize,
    pub teacher_ids: Vec<usize>,
    pub rival_ids: Vec<usize>,
    pub club_leaders: HashMap<ClubType, usize>,
    pub dead_students: Vec<usize>,
    pub missing_students: Vec<usize>,
    pub expelled_students: Vec<usize>,
    pub student_json_data: Vec<StudentJson>,
    pub population_manager: PopulationManager,
    pub interest_manager: InterestManager,
    pub opinions_learned: OpinionsLearned,
    pub cleaning_manager: CleaningManager,
    pub security_system: SecuritySystem,
    pub texture_manager: TextureManager,
    pub population: i32,
    pub school_atmosphere: f32,
    pub current_day: i32,
    pub week: i32,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct PopulationManager {
    pub target_population: i32,
    pub current_population: i32,
    pub spawn_rate: f32,
    pub despawn_rate: f32,
    pub student_prefabs: Vec<String>,
    pub spawn_points: Vec<(f32, f32, f32)>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct InterestManager {
    pub interests: HashMap<usize, HashMap<String, f32>>,
    pub topic_modifiers: HashMap<String, f32>,
    pub conversation_history: HashMap<usize, Vec<String>>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct OpinionsLearned {
    pub opinions: HashMap<usize, HashMap<usize, f32>>,
    pub rumors_spread: HashMap<usize, i32>,
    pub gossip_count: i32,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct CleaningManager {
    pub cleaning_students: Vec<usize>,
    pub dirty_areas: Vec<(f32, f32, f32)>,
    pub buckets: Vec<usize>,
    pub mops: Vec<usize>,
    pub trash_bags: Vec<usize>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct SecuritySystem {
    pub cameras_active: bool,
    pub cameras_broken: Vec<usize>,
    pub metal_detectors: bool,
    pub guards: Vec<usize>,
    pub patrol_routes: Vec<Vec<(f32, f32, f32)>>,
    pub alarm_triggered: bool,
    pub suspicion_level: f32,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct TextureManager {
    pub face_textures: HashMap<usize, String>,
    pub hair_textures: HashMap<usize, String>,
    pub uniform_textures: HashMap<ClubType, String>,
    pub accessory_textures: HashMap<usize, String>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct StudentJson {
    pub id: usize,
    pub name: String,
    pub first_name: String,
    pub last_name: String,
    pub persona: String,
    pub club: String,
    pub grade: i32,
    pub class: i32,
    pub seat: i32,
    pub strength: i32,
    pub hairstyle: i32,
    pub hair_color: String,
    pub eye_color: String,
    pub breast_size: f32,
    pub stockings: bool,
    pub accessories: Vec<String>,
    pub routine: Vec<String>,
    pub schedule: HashMap<i32, String>,
    pub crush: Option<usize>,
    pub rival: bool,
    pub club_leader: bool,
}

impl StudentManager {
    pub fn new() -> Self {
        Self {
            students: HashMap::new(),
            student_list: Vec::new(),
            max_students: 100,
            yandere_id: 0,
            senpai_id: 1,
            teacher_ids: vec![2, 3, 4, 5, 6],
            rival_ids: vec![10, 11, 12, 13, 14, 15, 16, 17, 18, 19],
            club_leaders: HashMap::new(),
            dead_students: Vec::new(),
            missing_students: Vec::new(),
            expelled_students: Vec::new(),
            student_json_data: Vec::new(),
            population_manager: PopulationManager::default(),
            interest_manager: InterestManager::default(),
            opinions_learned: OpinionsLearned::default(),
            cleaning_manager: CleaningManager::default(),
            security_system: SecuritySystem::default(),
            texture_manager: TextureManager::default(),
            population: 0,
            school_atmosphere: 1.0,
            current_day: 1,
            week: 1,
        }
    }

    pub fn add_student(&mut self, student: StudentState) -> bool {
        if self.students.len() >= self.max_students {
            return false;
        }
        let id = student.id;
        self.student_list.push(id);
        self.students.insert(id, student);
        self.population += 1;
        true
    }

    pub fn remove_student(&mut self, id: usize) -> Option<StudentState> {
        self.student_list.retain(|&x| x != id);
        self.population -= 1;
        self.students.remove(&id)
    }

    pub fn get_student(&self, id: usize) -> Option<&StudentState> {
        self.students.get(&id)
    }

    pub fn get_student_mut(&mut self, id: usize) -> Option<&mut StudentState> {
        self.students.get_mut(&id)
    }

    pub fn get_alive_students(&self) -> Vec<&StudentState> {
        self.students.values().filter(|s| s.is_alive).collect()
    }

    pub fn get_students_in_club(&self, club: ClubType) -> Vec<&StudentState> {
        self.students.values().filter(|s| s.club == club).collect()
    }

    pub fn kill_student(&mut self, id: usize, killer_id: usize) -> bool {
        if let Some(student) = self.students.get_mut(&id) {
            student.is_alive = false;
            self.dead_students.push(id);
            self.student_list.retain(|&x| x != id);
            
            if let Some(killer) = self.students.get_mut(&killer_id) {
                killer.witnessed_crimes.push(id);
            }
            true
        } else {
            false
        }
    }

    pub fn update_population(&mut self, delta_time: f32) {
        if self.population < self.population_manager.target_population {
            self.population_manager.current_population += 1;
            self.population += 1;
        }
    }

    pub fn update_school_atmosphere(&mut self, delta: f32) {
        let death_penalty = self.dead_students.len() as f32 * 0.05;
        let crime_penalty = self.opinions_learned.rumors_spread.len() as f32 * 0.02;
        self.school_atmosphere = (1.0 - death_penalty - crime_penalty).max(0.1).min(1.5);
    }

    pub fn next_day(&mut self) {
        self.current_day += 1;
        if self.current_day > 5 {
            self.current_day = 1;
            self.week += 1;
        }
        self.dead_students.clear();
        self.missing_students.clear();
        for student in self.students.values_mut() {
            student.interactions_today.clear();
            student.witnessed_crimes.clear();
            student.current_action = "Idle".to_string();
            student.routine_phase = 0;
        }
        self.opinions_learned.gossip_count = 0;
        self.cleaning_manager.cleaning_students.clear();
    }

    pub fn get_rival(&self, rival_name: &str) -> Option<&StudentState> {
        for id in &self.rival_ids {
            if let Some(student) = self.students.get(id) {
                if student.name == rival_name {
                    return Some(student);
                }
            }
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn student_manager_basic() {
        let mut manager = StudentManager::new();
        let student = StudentState {
            id: 1,
            name: "Test Student".to_string(),
            persona: PersonaType::None,
            club: ClubType::None,
            ..Default::default()
        };
        assert!(manager.add_student(student));
        assert_eq!(manager.population, 1);
        assert!(manager.get_student(1).is_some());
    }

    #[test]
    fn student_manager_kill() {
        let mut manager = StudentManager::new();
        let victim = StudentState {
            id: 10,
            name: "Victim".to_string(),
            ..Default::default()
        };
        let killer = StudentState {
            id: 0,
            name: "Killer".to_string(),
            ..Default::default()
        };
        manager.add_student(victim);
        manager.add_student(killer);
        
        assert!(manager.kill_student(10, 0));
        assert!(!manager.students.get(&10).map(|s| s.is_alive).unwrap_or(true));
        assert!(manager.dead_students.contains(&10));
    }

    #[test]
    fn student_manager_next_day() {
        let mut manager = StudentManager::new();
        let student = StudentState {
            id: 1,
            name: "Test".to_string(),
            ..Default::default()
        };
        manager.add_student(student);
        manager.dead_students.push(2);
        manager.opinions_learned.gossip_count = 5;
        
        manager.next_day();
        
        assert_eq!(manager.current_day, 2);
        assert!(manager.dead_students.is_empty());
        assert_eq!(manager.opinions_learned.gossip_count, 0);
    }
}