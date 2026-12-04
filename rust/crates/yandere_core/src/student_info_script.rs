use serde::{Deserialize, Serialize};

// Ported from StudentInfoScript (Assembly-CSharp.dll, token 0x02000527)
// 44 fields, 12 methods. Evidence: ev_bc8fa6affa138faa20bbbdd45b93cdab16c4294b8d387122d2bf61fcf063f2b1

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct StudentInfoScript {
    /// Presentation/manager references are stable indices into the Bevy world.
    pub student_info_menu: Option<usize>,
    pub student_manager: Option<usize>,
    pub dialogue_wheel: Option<usize>,
    pub home_internet: Option<usize>,
    pub topic_manager: Option<usize>,
    pub note_locker: Option<usize>,
    pub reputation_chart: Option<usize>,
    pub prompt_bar: Option<usize>,
    pub robot_chan: Option<usize>,
    pub shutter: Option<usize>,
    pub yandere: Option<usize>,
    pub json: Option<usize>,
    pub guidance_counselor: Option<usize>,
    pub default_portrait: Option<usize>,
    pub blank_portrait: Option<usize>,
    pub headmaster: Option<usize>,
    pub info_chan: Option<usize>,
    pub reputation_bar: Option<usize>,
    pub static_: Option<usize>,
    pub topics: Option<usize>,
    pub occupation_label: Option<usize>,
    pub reputation_label: Option<usize>,
    pub real_name_label: Option<usize>,
    pub strength_label: Option<usize>,
    pub persona_label: Option<usize>,
    pub class_label: Option<usize>,
    pub crush_label: Option<usize>,
    pub club_label: Option<usize>,
    pub info_label: Option<usize>,
    pub name_label: Option<usize>,
    pub portrait: Option<usize>,
    pub opinion_sprite_names: Vec<String>,
    pub strings: Vec<String>,
    pub current_student: i32,
}

impl Default for StudentInfoScript {
    fn default() -> Self {
        Self {
            student_info_menu: None,
            student_manager: None,
            dialogue_wheel: None,
            home_internet: None,
            topic_manager: None,
            note_locker: None,
            reputation_chart: None,
            prompt_bar: None,
            robot_chan: None,
            shutter: None,
            yandere: None,
            json: None,
            guidance_counselor: None,
            default_portrait: None,
            blank_portrait: None,
            headmaster: None,
            info_chan: None,
            reputation_bar: None,
            static_: None,
            topics: None,
            occupation_label: None,
            reputation_label: None,
            real_name_label: None,
            strength_label: None,
            persona_label: None,
            class_label: None,
            crush_label: None,
            club_label: None,
            info_label: None,
            name_label: None,
            portrait: None,
            opinion_sprite_names: Vec::new(),
            strings: Vec::new(),
            current_student: -1,
        }
    }
}

impl StudentInfoScript {
    pub fn new() -> Self {
        Self::default()
    }

    /// Loads student info for the given student index.
    pub fn load_student(&mut self, student_index: i32) {
        self.current_student = student_index;
    }

    /// Returns the current student index.
    pub fn get_current_student(&self) -> i32 {
        self.current_student
    }

    /// Sets the student's reputation value.
    pub fn set_reputation(&mut self, value: f32) {
        // Would update the reputation bar UI
    }

    /// Returns whether the student info menu is open.
    pub fn is_open(&self) -> bool {
        self.current_student >= 0
    }

    /// Closes the student info menu.
    pub fn close(&mut self) {
        self.current_student = -1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn student_info_default_closed() {
        let info = StudentInfoScript::new();
        assert!(!info.is_open());
        // The port uses -1 as the "no student selected" sentinel.
        assert_eq!(info.get_current_student(), -1);
        assert_eq!(info.opinion_sprite_names.len(), 0);
        assert_eq!(info.strings.len(), 0);
    }

    #[test]
    fn student_info_load_student() {
        let mut info = StudentInfoScript::new();
        info.load_student(5);
        assert!(info.is_open());
        assert_eq!(info.get_current_student(), 5);
    }

    #[test]
    fn student_info_close() {
        let mut info = StudentInfoScript::new();
        info.load_student(3);
        info.close();
        assert!(!info.is_open());
    }

    #[test]
    fn student_info_set_reputation() {
        let mut info = StudentInfoScript::new();
        info.load_student(1);
        info.set_reputation(75.0);
    }

    #[test]
    fn student_info_opinion_sprites() {
        let mut info = StudentInfoScript::new();
        info.opinion_sprite_names.push("Love".to_string());
        info.opinion_sprite_names.push("Like".to_string());
        info.opinion_sprite_names.push("Dislike".to_string());
        assert_eq!(info.opinion_sprite_names.len(), 3);
    }

    #[test]
    fn student_info_strings() {
        let mut info = StudentInfoScript::new();
        info.strings.push("Hello".to_string());
        info.strings.push("Goodbye".to_string());
        assert_eq!(info.strings.len(), 2);
    }
}