use serde::{Deserialize, Serialize};

// Ported from ReputationScript (Assembly-CSharp.dll, token 0x02000483)
// 16 fields, 6 methods. Evidence: ev_e4b8b7c20b6bf9271748c558e8b330d30649a501b76e3a2482c1247da9181ef6
// Reputation system: reputation calculation, student reputation tracking, crime detection.

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ReputationScript {
    pub active: bool,
    pub student_manager: Option<crate::student_manager_script::StudentManagerScript>,
    pub reputation: f32,
    pub max_reputation: f32,
    pub reputation_change: f32,
    pub crimes_committed: i32,
    pub students_witnessed: i32,
    pub witnesses_count: i32,
    pub has_witnessed_crime: bool,
    pub reputation_changed: bool,
    pub update_reputation: bool,
    pub update_student_reputation: bool,
    pub update_witness_reputation: bool,
    pub update_global_reputation: bool,
    pub update_student_manager_reputation: bool,
    pub update_globals_reputation: bool,
}

impl Default for ReputationScript {
    fn default() -> Self {
        Self {
            active: false,
            student_manager: None,
            reputation: 0.0,
            max_reputation: 100.0,
            reputation_change: 0.0,
            crimes_committed: 0,
            students_witnessed: 0,
            witnesses_count: 0,
            has_witnessed_crime: false,
            reputation_changed: false,
            update_reputation: false,
            update_student_reputation: false,
            update_witness_reputation: false,
            update_global_reputation: false,
            update_student_manager_reputation: false,
            update_globals_reputation: false,
        }
    }
}

impl ReputationScript {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn activate(&mut self) {
        self.active = true;
    }

    pub fn deactivate(&mut self) {
        self.active = false;
    }

    pub fn add_reputation(&mut self, amount: f32) {
        if self.active {
            self.reputation = (self.reputation + amount).clamp(0.0, self.max_reputation);
            self.reputation_changed = true;
        }
    }

    pub fn remove_reputation(&mut self, amount: f32) {
        if self.active {
            self.reputation = (self.reputation - amount).max(0.0);
            self.reputation_changed = true;
        }
    }

    pub fn record_crime(&mut self) {
        self.crimes_committed += 1;
        self.reputation_changed = true;
    }

    pub fn witness_crime(&mut self) {
        self.witnesses_count += 1;
        self.has_witnessed_crime = true;
    }

    pub fn update(&mut self, delta: f32) {
        if !self.active {
            return;
        }
        if self.reputation_changed {
            self.reputation_changed = false;
        }
    }

    pub fn get_reputation(&self) -> f32 {
        self.reputation
    }

    pub fn get_crimes_committed(&self) -> i32 {
        self.crimes_committed
    }

    pub fn get_witnesses_count(&self) -> i32 {
        self.witnesses_count
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reputation_default_inactive() {
        let reputation = ReputationScript::new();
        assert!(!reputation.active);
        assert_eq!(reputation.reputation, 0.0);
        assert_eq!(reputation.get_crimes_committed(), 0);
    }

    #[test]
    fn reputation_add_remove() {
        let mut reputation = ReputationScript::new();
        reputation.active = true;
        reputation.add_reputation(10.0);
        assert_eq!(reputation.get_reputation(), 10.0);
        reputation.remove_reputation(5.0);
        assert_eq!(reputation.get_reputation(), 5.0);
    }

    #[test]
    fn reputation_clamp() {
        let mut reputation = ReputationScript::new();
        reputation.active = true;
        reputation.add_reputation(200.0);
        assert_eq!(reputation.get_reputation(), 100.0);
        reputation.remove_reputation(200.0);
        assert_eq!(reputation.get_reputation(), 0.0);
    }

    #[test]
    fn reputation_record_crime() {
        let mut reputation = ReputationScript::new();
        reputation.active = true;
        reputation.record_crime();
        reputation.record_crime();
        assert_eq!(reputation.get_crimes_committed(), 2);
    }

    #[test]
    fn reputation_witness_crime() {
        let mut reputation = ReputationScript::new();
        reputation.active = true;
        reputation.witness_crime();
        reputation.witness_crime();
        assert_eq!(reputation.get_witnesses_count(), 2);
    }
}