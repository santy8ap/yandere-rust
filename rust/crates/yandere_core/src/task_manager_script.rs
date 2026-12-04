//! TaskManagerScript - Manages tasks, missions, and objectives
//! Ported from Assembly-CSharp.dll (Yandere Simulator)

use crate::enums::{TaskType, TaskStatus};
use crate::student_manager::StudentManager;
use crate::student_script::StudentScript;
use crate::weapon_script::WeaponScript;
use crate::yandere_script::YandereScript;
use crate::gravure_photo_shoot_script::GravurePhotoShootScript;

#[derive(Debug, Clone)]
pub struct Task {
    pub id: String,
    pub name: String,
    pub description: String,
    pub task_type: TaskType,
    pub status: TaskStatus,
    pub target_id: Option<usize>,
    pub location_entity: Option<usize>,
    pub required_item: Option<String>,
    pub time_limit: Option<f32>,
    pub time_remaining: Option<f32>,
    pub progress: f32,
    pub max_progress: f32,
    pub reward: Option<TaskReward>,
    pub prerequisites: Vec<String>,
    pub is_daily: bool,
    pub is_main_mission: bool,
}

#[derive(Debug, Clone)]
pub struct TaskDefinition {
    pub id: String,
    pub name: String,
    pub description: String,
    pub task_type: TaskType,
    pub default_reward: TaskReward,
    pub prerequisites: Vec<String>,
    pub is_daily: bool,
    pub is_main_mission: bool,
    pub time_limit: Option<f32>,
    pub location_hint: String,
}

#[derive(Debug, Clone)]
pub struct TaskReward {
    pub reputation: i32,
    pub money: i32,
    pub items: Vec<String>,
    pub abilities: Vec<String>,
    pub club_access: Option<String>,
}

#[derive(Debug, Clone)]
pub struct RivalTask {
    pub rival_name: String,
    pub task_id: String,
    pub elimination_method: String,
    pub difficulty: u8,
    pub required_items: Vec<String>,
    pub steps: Vec<RivalTaskStep>,
    pub current_step: usize,
}

#[derive(Debug, Clone)]
pub struct RivalTaskStep {
    pub description: String,
    pub completed: bool,
    pub location_entity: Option<usize>,
    pub required_action: String,
}

/// TaskManagerScript - Handles task/mission system (engine-agnostic)
#[derive(Debug, Clone)]
pub struct TaskManagerScript {
    pub student_manager_id: Option<usize>,
    pub weapon_manager_id: Option<usize>,
    pub yandere_id: Option<usize>,
    pub gravure_shoot_id: Option<usize>,
    
    pub active_tasks: std::collections::HashMap<String, Task>,
    pub completed_tasks: Vec<String>,
    pub failed_tasks: Vec<String>,
    pub task_definitions: std::collections::HashMap<String, TaskDefinition>,
    pub current_task: Option<String>,
    pub task_ui_entity: Option<usize>,
    pub task_text_entity: Option<usize>,
    pub task_marker_entity: Option<usize>,
    pub task_rewards: std::collections::HashMap<String, TaskReward>,
    pub task_progress: std::collections::HashMap<String, f32>,
    pub max_daily_tasks: usize,
    pub tasks_completed_today: usize,
    pub task_cooldowns: std::collections::HashMap<String, f32>,
    pub rival_tasks: std::collections::HashMap<String, RivalTask>,
    pub task_complete_sound_entity: Option<usize>,
    pub task_fail_sound_entity: Option<usize>,
    pub task_update_sound_entity: Option<usize>,
}

impl TaskManagerScript {
    pub fn new() -> Self {
        let mut task_definitions = std::collections::HashMap::new();
        task_definitions.insert("eliminate_rival".to_string(), TaskDefinition {
            id: "eliminate_rival".to_string(),
            name: "Eliminate Rival".to_string(),
            description: "Eliminate the current rival by any means necessary.".to_string(),
            task_type: TaskType::Elimination,
            default_reward: TaskReward { reputation: 50, money: 0, items: vec![], abilities: vec![], club_access: None },
            prerequisites: vec![], is_daily: false, is_main_mission: true, time_limit: None, location_hint: "School grounds".to_string(),
        });
        task_definitions.insert("befriend_rival".to_string(), TaskDefinition {
            id: "befriend_rival".to_string(),
            name: "Befriend Rival".to_string(),
            description: "Befriend the rival to eliminate them peacefully.".to_string(),
            task_type: TaskType::Social,
            default_reward: TaskReward { reputation: 30, money: 0, items: vec!["friendship_bracelet".to_string()], abilities: vec!["rival_trust".to_string()], club_access: None },
            prerequisites: vec![], is_daily: false, is_main_mission: true, time_limit: None, location_hint: "School grounds".to_string(),
        });
        task_definitions.insert("clean_clubroom".to_string(), TaskDefinition {
            id: "clean_clubroom".to_string(),
            name: "Clean Clubroom".to_string(),
            description: "Clean your club's room.".to_string(),
            task_type: TaskType::Cleaning,
            default_reward: TaskReward { reputation: 5, money: 100, items: vec![], abilities: vec![], club_access: None },
            prerequisites: vec![], is_daily: true, is_main_mission: false, time_limit: Some(3600.0), location_hint: "Club room".to_string(),
        });
        
        Self {
            student_manager_id: None,
            weapon_manager_id: None,
            yandere_id: None,
            gravure_shoot_id: None,
            active_tasks: std::collections::HashMap::new(),
            completed_tasks: Vec::new(),
            failed_tasks: Vec::new(),
            task_definitions,
            current_task: None,
            task_ui_entity: None,
            task_text_entity: None,
            task_marker_entity: None,
            task_rewards: std::collections::HashMap::new(),
            task_progress: std::collections::HashMap::new(),
            max_daily_tasks: 3,
            tasks_completed_today: 0,
            task_cooldowns: std::collections::HashMap::new(),
            rival_tasks: std::collections::HashMap::new(),
            task_complete_sound_entity: None,
            task_fail_sound_entity: None,
            task_update_sound_entity: None,
        }
    }
    
    pub fn initialize(
        &mut self, 
        student_manager_id: usize,
        weapon_manager_id: usize,
        yandere_id: usize,
        gravure_shoot_id: usize,
    ) {
        self.student_manager_id = Some(student_manager_id);
        self.weapon_manager_id = Some(weapon_manager_id);
        self.yandere_id = Some(yandere_id);
        self.gravure_shoot_id = Some(gravure_shoot_id);
        self.setup_task_rewards();
        self.setup_rival_tasks();
    }
    
    fn setup_task_rewards(&mut self) {
        self.task_rewards.insert("eliminate_rival".to_string(), TaskReward {
            reputation: 50, money: 0, items: vec!["rival_diary".to_string()], abilities: vec!["senpai_love".to_string()], club_access: None
        });
        self.task_rewards.insert("befriend_rival".to_string(), TaskReward {
            reputation: 30, money: 0, items: vec!["friendship_bracelet".to_string()], abilities: vec!["rival_trust".to_string()], club_access: None
        });
        self.task_rewards.insert("clean_clubroom".to_string(), TaskReward {
            reputation: 5, money: 100, items: vec![], abilities: vec![], club_access: None
        });
    }
    
    fn setup_rival_tasks(&mut self) {
        self.rival_tasks.insert("osana".to_string(), RivalTask {
            rival_name: "Osana Najimi".to_string(),
            task_id: "eliminate_osana".to_string(),
            elimination_method: "Multiple".to_string(),
            difficulty: 3,
            required_items: vec!["poison".to_string(), "knife".to_string()],
            steps: vec![RivalTaskStep { description: "Learn Osana's routine".to_string(), completed: false, location_entity: None, required_action: "observe".to_string() }, RivalTaskStep { description: "Steal Osana's phone".to_string(), completed: false, location_entity: None, required_action: "steal".to_string() }, RivalTaskStep { description: "Expose Osana's secret".to_string(), completed: false, location_entity: None, required_action: "expose".to_string() }, ],
            current_step: 0,
        });
    }
    
    pub fn start_task(&mut self, task_id: &str) -> bool {
        let definition = match self.task_definitions.get(task_id).cloned() { Some(def) => def, None => return false };
        for prereq in &definition.prerequisites { if !self.completed_tasks.contains(prereq) { return false; } }
        if definition.is_daily && self.tasks_completed_today >= self.max_daily_tasks { return false; }
        if let Some(cooldown) = self.task_cooldowns.get(task_id) { if *cooldown > 0.0 { return false; } }
        let task = Task {
            id: definition.id.clone(), name: definition.name.clone(), description: definition.description.clone(),
            task_type: definition.task_type, status: TaskStatus::Active, target_id: None, location_entity: None,
            required_item: None, time_limit: definition.time_limit, time_remaining: definition.time_limit,
            progress: 0.0, max_progress: 100.0, reward: Some(definition.default_reward.clone()),
            prerequisites: definition.prerequisites.clone(), is_daily: definition.is_daily, is_main_mission: definition.is_main_mission,
        };
        self.active_tasks.insert(task_id.to_string(), task);
        self.current_task = Some(task_id.to_string());
        self.update_task_ui();
        true
    }
    
    pub fn update_task_progress(&mut self, task_id: &str, progress: f32) {
        if let Some(task) = self.active_tasks.get_mut(task_id) {
            task.progress = (task.progress + progress).min(task.max_progress);
            self.task_progress.insert(task_id.to_string(), task.progress);
            if task.progress >= task.max_progress { self.complete_task(task_id); }
            self.update_task_ui();
        }
    }
    
    pub fn complete_task(&mut self, task_id: &str) {
        if let Some(mut task) = self.active_tasks.remove(task_id) {
            task.status = TaskStatus::Completed;
            if let Some(reward) = task.reward.take() { self.apply_reward(&reward); }
            self.completed_tasks.push(task_id.to_string());
            if task.is_daily { self.tasks_completed_today += 1; }
            self.task_cooldowns.insert(task_id.to_string(), 86400.0);
            self.current_task = None;
            self.update_task_ui();
        }
    }
    
    pub fn fail_task(&mut self, task_id: &str) {
        if let Some(mut task) = self.active_tasks.remove(task_id) {
            task.status = TaskStatus::Failed;
            self.failed_tasks.push(task_id.to_string());
            self.current_task = None;
            self.update_task_ui();
        }
    }
    
    fn apply_reward(&mut self, _reward: &TaskReward) {
        if let Some(_yandere_id) = self.yandere_id {
            // In a real implementation, this would get the YandereScript and apply rewards
            // For now, this is a placeholder
        }
    }
    
    fn update_task_ui(&mut self) {}
    
    pub fn get_current_task(&self) -> Option<&Task> {
        self.current_task.as_ref().and_then(|id| self.active_tasks.get(id))
    }
    
    pub fn get_task(&self, task_id: &str) -> Option<&Task> { self.active_tasks.get(task_id) }
    
    pub fn get_active_tasks(&self) -> Vec<&Task> { self.active_tasks.values().collect() }
    
    pub fn is_task_completed(&self, task_id: &str) -> bool {
        self.completed_tasks.iter().any(|completed| completed == task_id)
    }
    
    pub fn is_task_active(&self, task_id: &str) -> bool { self.active_tasks.contains_key(task_id) }
    
    pub fn get_rival_task(&self, rival_name: &str) -> Option<&RivalTask> { self.rival_tasks.get(rival_name) }
    
    pub fn advance_rival_task(&mut self, rival_name: &str) -> bool {
        let task_id = {
            if let Some(rival_task) = self.rival_tasks.get_mut(rival_name) {
                if rival_task.current_step < rival_task.steps.len() {
                    rival_task.steps[rival_task.current_step].completed = true;
                    rival_task.current_step += 1;
                    if rival_task.current_step >= rival_task.steps.len() {
                        Some(rival_task.task_id.clone())
                    } else {
                        None
                    }
                } else {
                    None
                }
            } else {
                None
            }
        };
        let completed = task_id.is_some();
        if let Some(task_id) = task_id {
            self.complete_task(&task_id);
        }
        completed
    }
    
    pub fn reset_daily_tasks(&mut self) {
        self.tasks_completed_today = 0;
        self.task_cooldowns.retain(|_, v| *v > 0.0);
    }
    
    pub fn update(&mut self, delta_time: f32) {
        let mut to_fail = Vec::new();
        for (id, task) in &mut self.active_tasks {
            if let Some(time_remaining) = task.time_remaining.as_mut() {
                *time_remaining -= delta_time;
                if *time_remaining <= 0.0 { to_fail.push(id.clone()); }
            }
        }
        for id in to_fail { self.fail_task(&id); }
        for cooldown in self.task_cooldowns.values_mut() { *cooldown = (*cooldown - delta_time).max(0.0); }
    }
}

impl Default for TaskManagerScript { fn default() -> Self { Self::new() } }
