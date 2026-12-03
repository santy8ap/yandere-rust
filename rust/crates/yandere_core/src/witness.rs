//! Port of the witness / report system (`StudentWitnessType`).
//!
//! The original records what each student has seen (murder, corpse, blood,
//! weapon, ...) and whether they report it.  This port keeps the witness
//! records and a small registry keyed by student id.

use serde::{Deserialize, Serialize};

use crate::enums::StudentWitnessType;

/// What a single student has witnessed.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct WitnessRecord {
    pub student_id: usize,
    pub ty: StudentWitnessType,
    /// Whether the student has already reported this to a teacher.
    pub reported: bool,
    /// Whether the student is currently fleeing (panic).
    pub fleeing: bool,
}

impl WitnessRecord {
    pub fn new(student_id: usize, ty: StudentWitnessType) -> Self {
        Self {
            student_id,
            ty,
            reported: false,
            fleeing: false,
        }
    }
}

/// Registry of what students have seen.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct WitnessSystem {
    records: Vec<WitnessRecord>,
}

impl WitnessSystem {
    pub fn new() -> Self {
        Self {
            records: Vec::new(),
        }
    }

    /// Record that a student witnessed something.
    pub fn witness(&mut self, student_id: usize, ty: StudentWitnessType) {
        if let Some(record) = self.records.iter_mut().find(|r| r.student_id == student_id) {
            // Keep the more severe witness type.
            if (record.ty as i32) < (ty as i32) {
                record.ty = ty;
            }
        } else {
            self.records.push(WitnessRecord::new(student_id, ty));
        }
    }

    pub fn get(&self, student_id: usize) -> Option<&WitnessRecord> {
        self.records.iter().find(|r| r.student_id == student_id)
    }

    pub fn mark_reported(&mut self, student_id: usize) {
        if let Some(record) = self.records.iter_mut().find(|r| r.student_id == student_id) {
            record.reported = true;
        }
    }

    pub fn set_fleeing(&mut self, student_id: usize, fleeing: bool) {
        if let Some(record) = self.records.iter_mut().find(|r| r.student_id == student_id) {
            record.fleeing = fleeing;
        }
    }

    /// All students who have witnessed something but not yet reported it.
    pub fn unreported(&self) -> Vec<usize> {
        self.records
            .iter()
            .filter(|r| !r.reported)
            .map(|r| r.student_id)
            .collect()
    }

    pub fn count(&self) -> usize {
        self.records.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::enums::StudentWitnessType;

    #[test]
    fn witness_and_get() {
        let mut sys = WitnessSystem::new();
        sys.witness(1, StudentWitnessType::Murder);
        assert_eq!(sys.get(1).map(|r| r.ty), Some(StudentWitnessType::Murder));
    }

    #[test]
    fn upgrade_severity() {
        let mut sys = WitnessSystem::new();
        sys.witness(1, StudentWitnessType::Blood);
        sys.witness(1, StudentWitnessType::Murder);
        assert_eq!(sys.get(1).map(|r| r.ty), Some(StudentWitnessType::Murder));
    }

    #[test]
    fn unreported() {
        let mut sys = WitnessSystem::new();
        sys.witness(1, StudentWitnessType::Corpse);
        sys.witness(2, StudentWitnessType::Blood);
        sys.mark_reported(1);
        assert_eq!(sys.unreported(), vec![2]);
    }
}
