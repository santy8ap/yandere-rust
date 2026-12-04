//! Ported from PhoneScript (Assembly-CSharp.dll)
//! Phone system for student interactions.

use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PhoneScript {
    pub phone_active: bool,
    pub student_id: i32,
    pub timer: f32,
    pub time_limit: f32,
    pub call_complete: bool,
}

impl Default for PhoneScript {
    fn default() -> Self {
        Self {
            phone_active: false,
            student_id: 0,
            timer: 0.0,
            time_limit: 0.0,
            call_complete: false,
        }
    }
}

impl PhoneScript {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn start_call(&mut self, student_id: i32) {
        self.phone_active = true;
        self.student_id = student_id;
        self.timer = 0.0;
        self.call_complete = false;
    }

    pub fn end_call(&mut self) {
        self.phone_active = false;
        self.call_complete = true;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn phone_default_inactive() {
        let phone = PhoneScript::new();
        assert!(!phone.phone_active);
        assert!(!phone.call_complete);
    }

    #[test]
    fn start_and_end_call() {
        let mut phone = PhoneScript::new();
        phone.start_call(5);
        assert!(phone.phone_active);
        assert_eq!(phone.student_id, 5);

        phone.end_call();
        assert!(!phone.phone_active);
        assert!(phone.call_complete);
    }
}