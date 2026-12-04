use serde::{Deserialize, Serialize};

// Ported from EndOfDayScript (Assembly-CSharp.dll, token 0x02000301)
// 132 fields, 18 methods. Evidence: ev_fbdfb0999197d2df11ba54eeea0f04e9ef4dce55ea5ffa0b83f27b5a08b098f9
// End-of-day sequence: reputation calculation, student expulsion, game over checks.

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct EndOfDayScript {
    pub removable_item_manager: Option<()>,
    pub hardware_manager: Option<()>,
    pub security_system: Option<()>,
    pub student_manager: Option<()>,
    pub pickaxe_prompt: Option<()>,
    pub weapon_manager: Option<()>,
    pub club_manager: Option<()>,
    pub heartbroken: Option<()>,
    pub incinerator: Option<()>,
    pub love_manager: Option<()>,
    pub rummage_spot: Option<()>,
    pub school_manga: Option<()>,
    pub void_goddess: Option<()>,
    pub wood_chipper: Option<()>,
    pub reputation: Option<()>,
    pub active: bool,
    pub day_ended: bool,
    pub reputation_penalty: f32,
    pub students_expelled: i32,
    pub game_over: bool,
}

impl Default for EndOfDayScript {
    fn default() -> Self {
        Self {
            removable_item_manager: None,
            hardware_manager: None,
            security_system: None,
            student_manager: None,
            pickaxe_prompt: None,
            weapon_manager: None,
            club_manager: None,
            heartbroken: None,
            incinerator: None,
            love_manager: None,
            rummage_spot: None,
            school_manga: None,
            void_goddess: None,
            wood_chipper: None,
            reputation: None,
            active: false,
            day_ended: false,
            reputation_penalty: 0.0,
            students_expelled: 0,
            game_over: false,
        }
    }
}

impl EndOfDayScript {
    pub fn new() -> Self {
        Self::default()
    }

    /// Starts the end-of-day sequence.
    pub fn start(&mut self) {
        self.active = true;
        self.day_ended = false;
        self.reputation_penalty = 0.0;
        self.students_expelled = 0;
        self.game_over = false;
    }

    /// Calculates end-of-day reputation changes.
    pub fn calculate_reputation(&mut self, penalty: f32) {
        self.reputation_penalty = penalty;
    }

    /// Expels a student and increments the counter.
    pub fn expel_student(&mut self) {
        self.students_expelled += 1;
    }

    /// Completes the end-of-day sequence.
    pub fn finish(&mut self) {
        self.day_ended = true;
        self.active = false;
    }

    /// Returns whether the end-of-day sequence is complete.
    pub fn is_complete(&self) -> bool {
        self.day_ended
    }

    /// Returns whether game over has been triggered.
    pub fn is_game_over(&self) -> bool {
        self.game_over
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn end_of_day_default_inactive() {
        let eod = EndOfDayScript::new();
        assert!(!eod.active);
        assert!(!eod.is_complete());
        assert!(!eod.is_game_over());
    }

    #[test]
    fn end_of_day_start_activates() {
        let mut eod = EndOfDayScript::new();
        eod.start();
        assert!(eod.active);
        assert!(!eod.is_complete());
    }

    #[test]
    fn end_of_day_finish_marks_complete() {
        let mut eod = EndOfDayScript::new();
        eod.start();
        eod.finish();
        assert!(eod.is_complete());
        assert!(!eod.active);
    }

    #[test]
    fn end_of_day_expel_student() {
        let mut eod = EndOfDayScript::new();
        eod.start();
        eod.expel_student();
        eod.expel_student();
        assert_eq!(eod.students_expelled, 2);
    }

    #[test]
    fn end_of_day_reputation_penalty() {
        let mut eod = EndOfDayScript::new();
        eod.calculate_reputation(-10.0);
        assert_eq!(eod.reputation_penalty, -10.0);
    }
}