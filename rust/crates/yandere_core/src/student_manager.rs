//! Port of `StudentManagerScript` — the central coordinator for all students.
//!
//! The original Unity `MonoBehaviour` manages spawning, updating, and coordinating
//! 100+ `StudentScript` instances. This port provides the core logic without
//! Unity dependencies; the Bevy layer handles spawning and per-frame updates.

use serde::{Deserialize, Serialize};

use crate::enums::{ClubType, PersonaType};
use crate::student_json::StudentJson;
use crate::student_routine::{ActionContext, StudentRoutine};
use crate::student_script::StudentScript;

/// Maximum number of student slots (matches original 101: 0 = Ayano, 1-100 = students).
pub const MAX_STUDENTS: usize = 101;

/// StudentManagerScript — coordinates all students in the school.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct StudentManager {
    /// All student data loaded from `Students.json` (index = student ID).
    pub students_json: Vec<StudentJson>,

    /// Runtime student scripts (index = student ID). None for empty/invalid slots.
    pub student_scripts: Vec<Option<StudentScript>>,

    /// Current patrol routes for teachers / delinquents.
    pub patrol_routes: Vec<Vec<crate::sim::schedule::LocationKey>>,

    /// List of students who witnessed something suspicious this frame.
    pub witness_list: Vec<usize>,

    /// Trash cans in the scene (for cleanup tasks).
    pub trash_cans: Vec<usize>,

    /// Bug listening devices placed by player.
    pub bug_lists: Vec<usize>,

    /// Interests learned by students (for social interactions).
    pub interests_learned: Vec<Vec<bool>>,

    /// Whether the student manager has been initialized.
    pub initialized: bool,

    /// Reference to the club manager (for club-related logic).
    pub club_manager: Option<usize>,

    /// Reference to the yandere (player) script.
    pub yandere: Option<usize>,
}

impl StudentManager {
    /// Create a new StudentManager with default state.
    pub fn new() -> Self {
        Self::default()
    }

    /// Load all student data from `Students.json`.
    pub fn load_students(&mut self) -> Result<(), crate::json_data::JsonDataError> {
        self.students_json = crate::student_json::load_default()?;
        self.student_scripts = vec![None; MAX_STUDENTS];
        self.interests_learned = vec![vec![false; 26]; MAX_STUDENTS];
        self.initialized = true;
        Ok(())
    }

    /// Initialize a student script for the given ID.
    /// Returns the created StudentScript.
    pub fn init_student(&mut self, id: usize, teacher: bool) -> Result<StudentScript, &'static str> {
        if id >= MAX_STUDENTS {
            return Err("Student ID out of range");
        }
        if id == 0 {
            return Err("ID 0 is reserved for Ayano (YandereScript)");
        }
        let json = self.students_json.get(id).ok_or("Student JSON not found")?;
        if !json.success() {
            return Err("Student JSON failed to load");
        }
        if json.schedule_blocks().is_empty() {
            return Err("Student has no schedule");
        }

        let script = StudentScript::new(id, json.clone(), teacher)?;

        self.student_scripts[id] = Some(script.clone());
        Ok(script)
    }

    /// Get a mutable reference to a student script by ID.
    pub fn get_student_mut(&mut self, id: usize) -> Option<&mut StudentScript> {
        self.student_scripts.get_mut(id)?.as_mut()
    }

    /// Get an immutable reference to a student script by ID.
    pub fn get_student(&self, id: usize) -> Option<&StudentScript> {
        self.student_scripts.get(id)?.as_ref()
    }

    /// Update all active students for the current hour.
    /// Returns a list of (student_id, routine_event) for students whose routine changed.
    pub fn update_all(&mut self, hour_time: f32, busy_flags: &[bool]) -> Vec<(usize, crate::student_routine::RoutineEvent)> {
        let mut events = Vec::new();
        for (id, script_opt) in self.student_scripts.iter_mut().enumerate() {
            if let Some(script) = script_opt {
                if id >= busy_flags.len() || !busy_flags[id] {
                    let distance = script.distance_to_destination();
                    let event = script.routine.update(hour_time, distance, busy_flags.get(id).copied().unwrap_or(false));
                    if event != crate::student_routine::RoutineEvent::None {
                        events.push((id, event));
                    }
                }
            }
        }
        events
    }

    /// Shuffle student positions (used for randomization).
    pub fn shuffle(&mut self, seed: i32) {
        use rand::{SeedableRng, seq::SliceRandom};
        let mut rng = rand::rngs::StdRng::seed_from_u64(seed as u64);
        let mut indices: Vec<usize> = (1..MAX_STUDENTS)
            .filter(|i| self.student_scripts[*i].is_some())
            .collect();
        indices.shuffle(&mut rng);
    }

    /// Set all students active/inactive (e.g., during cutscenes).
    pub fn set_students_active(&mut self, active: bool) {
        for script_opt in &mut self.student_scripts {
            if let Some(script) = script_opt {
                script.active = active;
            }
        }
    }

    /// Remove papers from all desks (end of day cleanup).
    pub fn remove_papers_from_desks(&mut self) {
        for script_opt in &mut self.student_scripts {
            if let Some(script) = script_opt {
                script.has_paper = false;
            }
        }
    }

    /// Pin down check — called when player is pinned by a teacher/delinquent.
    pub fn pin_down_check(&mut self) {
        // Original logic: checks if any teacher/delinquent can pin the player.
        // In the port, this is handled by the awareness system.
    }

    /// Get all alive student IDs.
    pub fn alive_student_ids(&self) -> Vec<usize> {
        self.student_scripts
            .iter()
            .enumerate()
            .filter_map(|(id, s)| s.as_ref().filter(|s| s.alive).map(|_| id))
            .collect()
    }

    /// Get student count (excluding empty slots and Ayano).
    pub fn student_count(&self) -> usize {
        self.student_scripts.iter().flatten().count()
    }

    /// Find a student by name (case-insensitive).
    pub fn find_by_name(&self, name: &str) -> Option<usize> {
        self.student_scripts.iter().enumerate().find_map(|(id, s)| {
            s.as_ref().filter(|s| s.json.name().eq_ignore_ascii_case(name)).map(|_| id)
        })
    }

    /// Get all students in a specific club.
    pub fn students_in_club(&self, club: ClubType) -> Vec<usize> {
        self.student_scripts
            .iter()
            .enumerate()
            .filter_map(|(id, s)| {
                s.as_ref().filter(|s| s.json.club() == club).map(|_| id)
            })
            .collect()
    }

    /// Get all students with a specific persona.
    pub fn students_with_persona(&self, persona: PersonaType) -> Vec<usize> {
        self.student_scripts
            .iter()
            .enumerate()
            .filter_map(|(id, s)| {
                s.as_ref().filter(|s| s.json.persona() == persona).map(|_| id)
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn loads_students_json() {
        let mut mgr = StudentManager::new();
        mgr.load_students().expect("load students");
        assert_eq!(mgr.students_json.len(), MAX_STUDENTS);
        assert_eq!(mgr.students_json[0].name(), "Ayano Aishi");
        assert!(mgr.students_json[1].success());
    }

    #[test]
    fn init_student_creates_script() {
        let mut mgr = StudentManager::new();
        mgr.load_students().expect("load students");
        let script = mgr.init_student(1, false).expect("init student 1");
        assert_eq!(script.id, 1);
        assert_eq!(script.json.name(), "Taro Yamada");
        assert!(mgr.student_scripts[1].is_some());
    }

    #[test]
    fn init_student_rejects_invalid_ids() {
        let mut mgr = StudentManager::new();
        mgr.load_students().expect("load students");
        assert!(mgr.init_student(0, false).is_err());
        assert!(mgr.init_student(MAX_STUDENTS, false).is_err());
    }

    #[test]
    fn alive_student_ids_returns_only_living() {
        let mut mgr = StudentManager::new();
        mgr.load_students().expect("load students");
        mgr.init_student(1, false).expect("init 1");
        mgr.init_student(2, false).expect("init 2");
        if let Some(s) = mgr.get_student_mut(2) {
            s.alive = false;
        }
        let alive = mgr.alive_student_ids();
        assert_eq!(alive, vec![1]);
    }
}