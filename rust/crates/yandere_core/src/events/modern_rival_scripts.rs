use serde::{Deserialize, Serialize};
use std::collections::HashMap;

use crate::enums::{
    ClubType, InstructionType, NextCriteriaType, PhaseOfDay, RivalEventType, StartCriteriaType,
    TimeOfDay,
};
use crate::student_manager::StudentManager;
use crate::student_script::StudentScript;
use crate::yandere_script::YandereScript;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ModernRivalEventScript {
    pub instructions: Vec<InstructionType>,
    pub alternate_event: Option<usize>,
    pub student_manager_id: Option<usize>,
    pub other_event: Option<usize>,
    pub event_subtitle_id: Option<usize>,
    pub yandere_id: Option<usize>,
    pub event_objects: Vec<usize>,
    pub overlay_textures: Vec<usize>,
    pub chars: Vec<usize>,
    pub char_ids: Vec<i32>,
    pub start_criteria: StartCriteriaType,
    pub next_criteria: NextCriteriaType,
    pub day_phase: PhaseOfDay,
    pub time_of_day: TimeOfDay,
    pub event_id: RivalEventType,
    pub special_case_timer: f32,
    pub audio_timer: f32,
    pub start_timer: f32,
    pub time_limit: f32,
    pub start_time: f32,
    pub wait_timer: f32,
    pub end_time: f32,
    pub timer: f32,
    pub disable_blendshapes: bool,
    pub dynamic_population: bool,
    pub already_populated: bool,
    pub sync_anim_to_audio: bool,
    pub cancel_on_death: bool,
    pub event_phase: i32,
    pub current_instruction_index: usize,
    pub is_active: bool,
    pub event_complete: bool,
}

impl Default for ModernRivalEventScript {
    fn default() -> Self {
        Self {
            instructions: Vec::new(),
            alternate_event: None,
            student_manager_id: None,
            other_event: None,
            event_subtitle_id: None,
            yandere_id: None,
            event_objects: Vec::new(),
            overlay_textures: Vec::new(),
            chars: Vec::new(),
            char_ids: Vec::new(),
            start_criteria: StartCriteriaType::BagSet,
            next_criteria: NextCriteriaType::TimeLimit,
            day_phase: PhaseOfDay::None,
            time_of_day: TimeOfDay::Morning,
            event_id: RivalEventType::None,
            special_case_timer: 0.0,
            audio_timer: 0.0,
            start_timer: 0.0,
            time_limit: 0.0,
            start_time: 0.0,
            wait_timer: 0.0,
            end_time: 0.0,
            timer: 0.0,
            disable_blendshapes: false,
            dynamic_population: false,
            already_populated: false,
            sync_anim_to_audio: false,
            cancel_on_death: false,
            event_phase: 0,
            current_instruction_index: 0,
            is_active: false,
            event_complete: false,
        }
    }
}

impl ModernRivalEventScript {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn initialize(&mut self, student_manager_id: usize, yandere_id: usize) {
        self.student_manager_id = Some(student_manager_id);
        self.yandere_id = Some(yandere_id);
    }

    pub fn start_event(
        &mut self,
        event_id: RivalEventType,
        day_phase: PhaseOfDay,
        time_of_day: TimeOfDay,
    ) {
        self.event_id = event_id;
        self.day_phase = day_phase;
        self.time_of_day = time_of_day;
        self.is_active = true;
        self.event_phase = 0;
        self.current_instruction_index = 0;
        self.timer = 0.0;
        self.event_complete = false;
    }

    pub fn update(
        &mut self,
        delta_time: f32,
        student_manager: &StudentManager,
        _yandere: &mut YandereScript,
    ) -> bool {
        if !self.is_active || self.event_complete {
            return false;
        }

        self.timer += delta_time;

        if self.time_limit > 0.0 && self.timer >= self.time_limit {
            self.end_event();
            return true;
        }

        if self.current_instruction_index < self.instructions.len() {
            let instruction = self.instructions[self.current_instruction_index];
            if self.check_instruction_complete(instruction, student_manager) {
                self.current_instruction_index += 1;
                if self.current_instruction_index >= self.instructions.len() {
                    self.complete_event();
                    return true;
                }
            }
        }

        false
    }

    fn check_instruction_complete(
        &self,
        instruction: InstructionType,
        student_manager: &StudentManager,
    ) -> bool {
        match instruction {
            InstructionType::Stay => self.timer >= 1.0,
            InstructionType::Travel => {
                if let Some(student_id) = self.chars.first() {
                    student_manager.get_student(*student_id).is_some()
                } else {
                    false
                }
            }
        }
    }

    fn complete_event(&mut self) {
        self.is_active = false;
        self.event_complete = true;
        self.event_phase = 0;
    }

    fn end_event(&mut self) {
        self.is_active = false;
        self.event_complete = false;
    }

    pub fn set_alternate_event(&mut self, event_id: usize) {
        self.alternate_event = Some(event_id);
    }

    pub fn add_character(&mut self, student_id: usize, char_id: i32) {
        self.chars.push(student_id);
        self.char_ids.push(char_id);
    }

    pub fn add_event_object(&mut self, object_id: usize) {
        self.event_objects.push(object_id);
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ModernRivalSabotageScript {
    pub sabotage_id: String,
    pub rival_name: String,
    pub difficulty: u8,
    pub required_items: Vec<String>,
    pub steps: Vec<SabotageStep>,
    pub current_step: usize,
    pub is_active: bool,
    pub sabotage_complete: bool,
    pub failed: bool,
    pub time_limit: f32,
    pub timer: f32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SabotageStep {
    pub description: String,
    pub location: String,
    pub required_action: String,
    pub completed: bool,
    pub target_student: Option<usize>,
    pub required_item: Option<String>,
}

impl Default for ModernRivalSabotageScript {
    fn default() -> Self {
        Self {
            sabotage_id: String::new(),
            rival_name: String::new(),
            difficulty: 1,
            required_items: Vec::new(),
            steps: Vec::new(),
            current_step: 0,
            is_active: false,
            sabotage_complete: false,
            failed: false,
            time_limit: 0.0,
            timer: 0.0,
        }
    }
}

impl ModernRivalSabotageScript {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn start_sabotage(&mut self, sabotage_id: &str, rival: &str, difficulty: u8) {
        for step in &mut self.steps {
            step.completed = false;
        }
        self.sabotage_id = sabotage_id.to_string();
        self.rival_name = rival.to_string();
        self.difficulty = difficulty;
        self.is_active = true;
        self.sabotage_complete = false;
        self.failed = false;
        self.current_step = 0;
        self.timer = 0.0;
        self.time_limit = 3600.0 * difficulty as f32;
    }

    pub fn add_step(&mut self, step: SabotageStep) {
        self.steps.push(step);
    }

    pub fn update(&mut self, delta_time: f32) -> bool {
        if !self.is_active || self.sabotage_complete || self.failed {
            return false;
        }

        self.timer += delta_time;

        if self.timer >= self.time_limit {
            self.failed = true;
            self.is_active = false;
            return true;
        }

        if self.current_step < self.steps.len() {
            if self.steps[self.current_step].completed {
                self.current_step += 1;
                if self.current_step >= self.steps.len() {
                    self.complete_sabotage();
                    return true;
                }
            }
        }

        false
    }

    pub fn complete_step(&mut self, step_index: usize) -> bool {
        if self.is_active
            && !self.sabotage_complete
            && !self.failed
            && step_index < self.steps.len()
            && step_index == self.current_step
            && !self.steps[step_index].completed
        {
            self.steps[step_index].completed = true;
            true
        } else {
            false
        }
    }

    fn complete_sabotage(&mut self) {
        self.sabotage_complete = true;
        self.is_active = false
    }

    pub fn fail_sabotage(&mut self) {
        self.failed = true;
        self.is_active = false;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn modern_rival_event_basic() {
        let mut event = ModernRivalEventScript::new();
        event.initialize(1, 2);
        assert!(event.student_manager_id.is_some());
        assert!(event.yandere_id.is_some());
    }

    #[test]
    fn modern_rival_sabotage_flow() {
        let mut sabotage = ModernRivalSabotageScript::new();
        sabotage.start_sabotage("sabotage_osana", "Osana", 3);

        sabotage.add_step(SabotageStep {
            description: "Steal phone".to_string(),
            location: "School".to_string(),
            required_action: "steal".to_string(),
            completed: false,
            target_student: None,
            required_item: Some("phone".to_string()),
        });

        assert!(sabotage.is_active);
        assert_eq!(sabotage.current_step, 0);

        assert!(sabotage.complete_step(0));
        assert!(!sabotage.complete_step(0));
        assert!(sabotage.update(0.0));
        assert_eq!(sabotage.current_step, 1);
        assert!(sabotage.sabotage_complete);
        sabotage.start_sabotage("sabotage_osana", "Osana", 3);
        assert!(!sabotage.steps[0].completed);
        assert!(!sabotage.update(0.0));
        sabotage.fail_sabotage();
        assert!(!sabotage.complete_step(0));
    }
}
