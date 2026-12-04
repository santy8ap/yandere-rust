//! Student Info Menu - Displays student details, reputation, relationships

use serde::{Deserialize, Serialize};
use crate::student_script::StudentScript;

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct StudentInfoMenuScript {
    pub student_id: Option<usize>,
    pub name_label: Option<u64>,
    pub portrait: Option<u64>,
    pub persona_label: Option<u64>,
    pub club_label: Option<u64>,
    pub crush_label: Option<u64>,
    pub strength_label: Option<u64>,
    pub reputation_label: Option<u64>,
    pub schedule_panel: Option<u64>,
    pub traits_panel: Option<u64>,
    pub notes_panel: Option<u64>,
    pub photos_panel: Option<u64>,
    pub reputation_bar: Option<u64>,
    pub friendship_bar: Option<u64>,
    pub known_info: Vec<String>,
    pub is_open: bool,
}

impl StudentInfoMenuScript {
    pub fn new() -> Self { Self::default() }

    pub fn show_student(&mut self, student: &StudentScript) {
        self.student_id = Some(student.id);
        self.known_info.clear();
        // Populate with student data
    }

    pub fn close(&mut self) {
        self.is_open = false;
        self.student_id = None;
    }
}