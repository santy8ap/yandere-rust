//! Ported from TranqCaseScript (Assembly-CSharp.dll)
//! Tranquilizer case system for peaceful elimination.

use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TranqCaseScript {
    pub occupied: bool,
    pub open: bool,
    pub victim_id: i32,
}

impl Default for TranqCaseScript {
    fn default() -> Self {
        Self {
            occupied: false,
            open: false,
            victim_id: 0,
        }
    }
}

impl TranqCaseScript {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn open_case(&mut self) {
        self.open = true;
    }

    pub fn close_case(&mut self) {
        self.open = false;
    }

    pub fn occupy(&mut self, victim_id: i32) {
        self.occupied = true;
        self.victim_id = victim_id;
    }

    pub fn vacate(&mut self) {
        self.occupied = false;
        self.victim_id = 0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tranq_case_default_empty() {
        let case = TranqCaseScript::new();
        assert!(!case.occupied);
        assert!(!case.open);
        assert_eq!(case.victim_id, 0);
    }

    #[test]
    fn open_close_case() {
        let mut case = TranqCaseScript::new();
        case.open_case();
        assert!(case.open);
        case.close_case();
        assert!(!case.open);
    }

    #[test]
    fn occupy_and_vacate() {
        let mut case = TranqCaseScript::new();
        case.occupy(5);
        assert!(case.occupied);
        assert_eq!(case.victim_id, 5);

        case.vacate();
        assert!(!case.occupied);
        assert_eq!(case.victim_id, 0);
    }
}