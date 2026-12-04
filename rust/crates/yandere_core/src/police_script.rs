//! Port of `PoliceScript` — the police investigation system.
//!
//! The original handles police arrival, corpse detection, investigation phases,
//! and the end-of-day police sequence. It manages the investigation timer,
//! student questioning, and determines if the player gets arrested.

use serde::{Deserialize, Serialize};

use crate::enums::{ClubType, PersonaType};
use crate::globals::game_globals;
use crate::student_script::StudentScript;
use crate::yandere_script::YandereScript;

/// Phase of police investigation.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum PolicePhase {
    None, EnRoute, Investigating, Questioning, Finished, Arrested,
}

/// Type of evidence found by police.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum EvidenceType {
    Corpse, Weapon, BloodPool, BloodyWeapon, BloodyUniform,
    DismemberedParts, TranqNeedle, Poison, SuspiciousBehavior,
}

/// Result of police investigation.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PoliceResult {
    pub arrested: bool,
    pub evidence_found: bool,
    pub witnesses_questioned: usize,
    pub phase: PolicePhase,
}

/// PoliceScript — manages police investigation and end-of-day sequence.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PoliceScript {
    pub student_manager_id: Option<usize>,
    pub yandere_id: Option<usize>,
    pub low_rep_game_over_id: Option<usize>,
    pub corpse_id: Option<usize>,
    pub murder_weapon_id: Option<usize>,
    pub blood_pool_id: Option<usize>,
    pub bloody_weapon_id: Option<usize>,
    pub bloody_uniform_id: Option<usize>,
    pub body_part_ids: Vec<usize>,
    pub tranq_needle_id: Option<usize>,
    pub poison_id: Option<usize>,
    pub phase: PolicePhase,
    pub investigation_timer: f32,
    pub investigation_time_limit: f32,
    pub police_arrived: bool,
    pub police_called: bool,
    pub player_arrested: bool,
    pub game_over: bool,
    pub end_of_day: bool,
    pub investigation_complete: bool,
    pub corpses_found: usize,
    pub weapons_found: usize,
    pub blood_pools_found: usize,
    pub bloody_weapons_found: usize,
    pub bloody_uniforms_found: usize,
    pub body_parts_found: usize,
    pub tranq_needles_found: usize,
    pub poison_found: bool,
    pub suspicious_behaviors: usize,
    pub students_questioned: usize,
    pub total_students_to_question: usize,
    pub questioning_timer: f32,
    pub questioning_interval: f32,
    pub current_suspect: Option<usize>,
    pub show_dialogue: bool,
    pub dialogue_lines: Vec<String>,
    pub current_dialogue_index: usize,
    pub dialogue_timer: f32,
    pub dialogue_duration: f32,
    pub fade_timer: f32,
    pub fade_duration: f32,
    pub police_siren_timer: f32,
    pub police_siren_duration: f32,
}

impl PoliceScript {
    pub fn new() -> Self {
        Self {
            student_manager_id: None, yandere_id: None, low_rep_game_over_id: None,
            corpse_id: None, murder_weapon_id: None, blood_pool_id: None,
            bloody_weapon_id: None, bloody_uniform_id: None, body_part_ids: Vec::new(),
            tranq_needle_id: None, poison_id: None, phase: PolicePhase::None,
            investigation_timer: 0.0, investigation_time_limit: 300.0,
            police_arrived: false, police_called: false, player_arrested: false,
            game_over: false, end_of_day: false, investigation_complete: false,
            corpses_found: 0, weapons_found: 0, blood_pools_found: 0,
            bloody_weapons_found: 0, bloody_uniforms_found: 0, body_parts_found: 0,
            tranq_needles_found: 0, poison_found: false, suspicious_behaviors: 0,
            students_questioned: 0, total_students_to_question: 0, questioning_timer: 0.0,
            questioning_interval: 10.0, current_suspect: None, show_dialogue: false,
            dialogue_lines: Vec::new(), current_dialogue_index: 0, dialogue_timer: 0.0,
            dialogue_duration: 3.0, fade_timer: 0.0, fade_duration: 2.0,
            police_siren_timer: 0.0, police_siren_duration: 5.0,
        }
    }

    pub fn start(&mut self) {
        self.phase = PolicePhase::None; self.investigation_timer = 0.0;
        self.police_arrived = false; self.police_called = false; self.player_arrested = false;
        self.game_over = false; self.end_of_day = false; self.investigation_complete = false;
        self.show_dialogue = false; self.current_dialogue_index = 0;
    }

    pub fn call_police(&mut self) {
        if !self.police_called && self.phase == PolicePhase::None {
            self.police_called = true; self.phase = PolicePhase::EnRoute;
            self.police_siren_timer = self.police_siren_duration;
            self.setup_dialogue(vec!["Police have been called!".into(), "They will arrive shortly.".into()]);
        }
    }

    pub fn check_police_conditions(&mut self, yandere: &YandereScript) {
        let mut should_call = false;
        if self.corpses_found > 0 || self.weapons_found > 0 || self.blood_pools_found > 0 { should_call = true; }
        if yandere.bloody_uniform { should_call = true; }
        if self.suspicious_behaviors > 2 { should_call = true; }
        if should_call && !self.police_called { self.call_police(); }
    }

    // ===== Investigation =====

    pub fn begin_investigation(&mut self) {
        self.phase = PolicePhase::Investigating;
        self.police_arrived = true;
        self.investigation_timer = self.investigation_time_limit;
        self.police_siren_timer = 0.0;
        self.setup_dialogue(vec!["Police have arrived!".into(), "They are securing the scene.".into(), "Do not leave the school grounds.".into()]);
    }

    pub fn update_investigation(&mut self, dt: f32, yandere: &mut YandereScript, students: &[StudentScript]) {
        match self.phase {
            PolicePhase::EnRoute => {
                self.police_siren_timer -= dt;
                if self.police_siren_timer <= 0.0 { self.begin_investigation(); }
            }
            PolicePhase::Investigating => {
                self.investigation_timer -= dt;
                self.scan_for_evidence(yandere, students);
                if self.investigation_timer <= 0.0 { self.begin_questioning(); }
            }
            PolicePhase::Questioning => { self.update_questioning(dt, students); }
            PolicePhase::Finished => { self.conclude_investigation(yandere); }
            _ => {}
        }
    }

    fn scan_for_evidence(&mut self, yandere: &YandereScript, _students: &[StudentScript]) {
        if yandere.bloody_uniform && self.bloody_uniforms_found == 0 {
            self.bloody_uniforms_found = 1; self.add_dialogue("Bloody uniform detected on suspect!".into());
        }
        if yandere.bloody_weapon && self.bloody_weapons_found == 0 {
            self.bloody_weapons_found = 1; self.add_dialogue("Bloody weapon detected!".into());
        }
        if yandere.is_insane { self.suspicious_behaviors += 1; }
    }

    pub fn begin_questioning(&mut self) {
        self.phase = PolicePhase::Questioning;
        self.investigation_complete = true;
        self.total_students_to_question = 10;
        self.questioning_timer = self.questioning_interval;
        self.setup_dialogue(vec!["Investigation complete. Now questioning students.".into(), "Please remain calm.".into()]);
    }

    fn update_questioning(&mut self, dt: f32, _students: &[StudentScript]) {
        self.questioning_timer -= dt;
        if self.questioning_timer <= 0.0 && self.students_questioned < self.total_students_to_question {
            self.students_questioned += 1;
            self.questioning_timer = self.questioning_interval;
            if self.students_questioned >= self.total_students_to_question { self.conclude_investigation_placeholder(); }
        }
    }

    fn conclude_investigation_placeholder(&mut self) {
        self.phase = PolicePhase::Finished;
    }

    pub fn conclude_investigation(&mut self, yandere: &mut YandereScript) {
        let mut arrest = false; let mut evidence_found = false;
        if self.bloody_uniforms_found > 0 && yandere.bloody_uniform {
            arrest = true; evidence_found = true; self.add_dialogue("Suspect is covered in blood!".into());
        }
        if self.bloody_weapons_found > 0 && yandere.bloody_weapon {
            arrest = true; evidence_found = true; self.add_dialogue("Suspect is carrying a bloody weapon!".into());
        }
        if self.weapons_found > 0 && yandere.equipped_weapon.is_some() {
            arrest = true; evidence_found = true; self.add_dialogue("Murder weapon found on suspect!".into());
        }
        if self.corpses_found > 0 && yandere.kills_today > 0 {
            arrest = true; evidence_found = true; self.add_dialogue("Corpses found matching suspect's kills!".into());
        }
        if yandere.reputation.value() < -33.33 && self.suspicious_behaviors > 0 {
            arrest = true; self.add_dialogue("Suspect has a terrible reputation!".into());
        }
        if self.poison_found && yandere.can_tranq {
            arrest = true; evidence_found = true; self.add_dialogue("Poison detected on suspect!".into());
        }
        self.player_arrested = arrest;
        self.phase = if arrest { PolicePhase::Arrested } else { PolicePhase::Finished };
        self.investigation_complete = true;
        if arrest { self.show_arrest_sequence(yandere); } else { self.show_release_sequence(); }
    }

    fn show_arrest_sequence(&mut self, yandere: &mut YandereScript) {
        self.setup_dialogue(vec!["You're under arrest!".into(), "You have the right to remain silent.".into(), "Anything you say can and will be used against you.".into(), "GAME OVER".into()]);
        yandere.can_move = false; self.game_over = true;
    }

    fn show_release_sequence(&mut self) {
        self.setup_dialogue(vec!["No evidence found linking you to the crime.".into(), "You are free to go.".into(), "But we'll be watching you.".into()]);
    }

    // ===== Dialogue System =====

    fn setup_dialogue(&mut self, lines: Vec<String>) {
        self.dialogue_lines = lines;
        self.current_dialogue_index = 0;
        self.show_dialogue = true;
        self.dialogue_timer = self.dialogue_duration;
    }

    fn add_dialogue(&mut self, line: String) {
        self.dialogue_lines.push(line);
    }

    pub fn update_dialogue(&mut self, dt: f32) {
        if self.show_dialogue && !self.dialogue_lines.is_empty() {
            self.dialogue_timer -= dt;
            if self.dialogue_timer <= 0.0 {
                self.current_dialogue_index += 1;
                if self.current_dialogue_index >= self.dialogue_lines.len() {
                    self.show_dialogue = false;
                    self.current_dialogue_index = 0;
                } else {
                    self.dialogue_timer = self.dialogue_duration;
                }
            }
        }
    }

    pub fn get_current_dialogue(&self) -> Option<&str> {
        if self.show_dialogue && self.current_dialogue_index < self.dialogue_lines.len() {
            Some(&self.dialogue_lines[self.current_dialogue_index])
        } else { None }
    }

    // ===== Evidence Registration =====

    pub fn register_corpse(&mut self) {
        self.corpses_found += 1;
        if self.phase != PolicePhase::None { self.add_dialogue("Corpse discovered!".into()); }
    }

    pub fn register_weapon(&mut self) { self.weapons_found += 1; }
    pub fn register_blood_pool(&mut self) { self.blood_pools_found += 1; }
    pub fn register_bloody_weapon(&mut self) { self.bloody_weapons_found += 1; }
    pub fn register_bloody_uniform(&mut self) { self.bloody_uniforms_found += 1; }
    pub fn register_body_part(&mut self) { self.body_parts_found += 1; }
    pub fn register_tranq_needle(&mut self) { self.tranq_needles_found += 1; }
    pub fn register_poison(&mut self) { self.poison_found = true; }
    pub fn register_suspicious_behavior(&mut self) { self.suspicious_behaviors += 1; }

    // ===== Update =====

    pub fn update(&mut self, dt: f32, yandere: &mut YandereScript, students: &[StudentScript]) {
        self.update_investigation(dt, yandere, students);
        self.update_dialogue(dt);
        if self.fade_timer > 0.0 { self.fade_timer -= dt; }
        if self.end_of_day && !self.investigation_complete { self.call_police(); }
    }

    // ===== End of Day =====

    pub fn trigger_end_of_day(&mut self) {
        self.end_of_day = true;
        if !self.police_called { self.call_police(); }
    }

    // ===== Getters =====

    pub fn is_active(&self) -> bool { self.phase != PolicePhase::None }
    pub fn is_investigating(&self) -> bool { self.phase == PolicePhase::Investigating }
    pub fn is_questioning(&self) -> bool { self.phase == PolicePhase::Questioning }
    pub fn is_arrested(&self) -> bool { self.player_arrested }

    pub fn get_investigation_progress(&self) -> f32 {
        if self.investigation_time_limit > 0.0 { 1.0 - (self.investigation_timer / self.investigation_time_limit) } else { 1.0 }
    }

    pub fn get_result(&self) -> PoliceResult {
        PoliceResult {
            arrested: self.player_arrested,
            evidence_found: self.corpses_found > 0 || self.weapons_found > 0 || self.blood_pools_found > 0,
            witnesses_questioned: self.students_questioned,
            phase: self.phase,
        }
    }
}

impl Default for PoliceScript { fn default() -> Self { Self::new() } }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn police_called_on_corpse() {
        let mut police = PoliceScript::new();
        let mut yandere = YandereScript::new();
        police.register_corpse();
        police.check_police_conditions(&yandere);
        assert!(police.police_called);
        assert_eq!(police.phase, PolicePhase::EnRoute);
    }

    #[test]
    fn arrest_on_bloody_uniform() {
        let mut police = PoliceScript::new();
        let mut yandere = YandereScript::new();
        yandere.bloody_uniform = true; yandere.kills_today = 1;
        police.register_corpse(); police.begin_investigation();
        police.conclude_investigation(&mut yandere);
        assert!(police.is_arrested()); assert!(police.player_arrested);
    }

    #[test]
    fn no_arrest_when_clean() {
        let mut police = PoliceScript::new();
        let mut yandere = YandereScript::new();
        yandere.bloody_uniform = false; yandere.bloody_weapon = false;
        yandere.kills_today = 0; yandere.equipped_weapon = None;
        yandere.reputation = crate::sim::reputation::Reputation::new(0.0);
        police.register_corpse(); police.begin_investigation();
        police.conclude_investigation(&mut yandere);
        assert!(!police.is_arrested());
    }

    #[test]
    fn investigation_phases() {
        let mut police = PoliceScript::new();
        assert_eq!(police.phase, PolicePhase::None);
        police.call_police(); assert_eq!(police.phase, PolicePhase::EnRoute);
        police.police_siren_timer = 0.0;
        police.update_investigation(0.0, &mut YandereScript::new(), &[]);
        assert_eq!(police.phase, PolicePhase::Investigating);
        police.investigation_timer = 0.0;
        police.update_investigation(0.0, &mut YandereScript::new(), &[]);
        assert_eq!(police.phase, PolicePhase::Questioning);
    }
}